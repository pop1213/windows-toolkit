<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { 
  Terminal, Play, Copy, Check, Plus, Trash2, 
  Globe, Heading, FileText, AlertCircle, RefreshCw
} from 'lucide-vue-next'

// State for Raw Command Input
const rawCurl = ref('')
const parseError = ref('')

// Structured Request State
const requestMethod = ref('GET')
const requestUrl = ref('https://httpbin.org/get')
const requestBody = ref('')

interface KeyVal {
  key: string
  value: string
  enabled: boolean
}

const headers = ref<KeyVal[]>([
  { key: 'Accept', value: 'application/json', enabled: true },
  { key: 'User-Agent', value: 'Windows-Toolkit/1.0', enabled: true }
])

const queryParams = ref<KeyVal[]>([])

// UI State
const activeTab = ref('params') // 'params' | 'headers' | 'body'
const isSending = ref(false)
const copiedType = ref('')

// Response State
const hasResponse = ref(false)
const responseStatus = ref(0)
const responseTime = ref(0)
const responseHeaders = ref<string[]>([])
const responseBody = ref('')
const curlStderr = ref('')

// Helper for UI Copy feedback
const triggerCopy = (text: string, type: string) => {
  navigator.clipboard.writeText(text)
  copiedType.value = type
  setTimeout(() => {
    if (copiedType.value === type) copiedType.value = ''
  }, 2000)
}

// cURL Parser Logic
const parseRawCurl = () => {
  parseError.value = ''
  if (!rawCurl.value.trim()) {
    parseError.value = '请输入 cURL 命令'
    return
  }

  try {
    // 1. Line continuations cleanup
    const cleaned = rawCurl.value.replace(/\\\r?\n/g, ' ')
    
    // 2. Tokenizer respecting quotes
    const tokens: string[] = []
    let currentToken = ''
    let inSingleQuote = false
    let inDoubleQuote = false
    let escaped = false

    for (let i = 0; i < cleaned.length; i++) {
      const char = cleaned[i]

      if (escaped) {
        currentToken += char
        escaped = false
        continue
      }

      if (char === '\\') {
        escaped = true
        continue
      }

      if (char === "'" && !inDoubleQuote) {
        inSingleQuote = !inSingleQuote
        continue
      }

      if (char === '"' && !inSingleQuote) {
        inDoubleQuote = !inDoubleQuote
        continue
      }

      if ((char === ' ' || char === '\t' || char === '\n' || char === '\r') && !inSingleQuote && !inDoubleQuote) {
        if (currentToken) {
          tokens.push(currentToken)
          currentToken = ''
        }
      } else {
        currentToken += char
      }
    }
    if (currentToken) {
      tokens.push(currentToken)
    }

    if (tokens.length === 0) {
      parseError.value = '无法解析为空的命令'
      return
    }

    // 3. Process tokens
    let method = 'GET'
    let url = ''
    const parsedHeaders: KeyVal[] = []
    let body = ''

    let i = tokens[0].toLowerCase() === 'curl' ? 1 : 0

    while (i < tokens.length) {
      const token = tokens[i]
      if (token === '-X' || token === '--request') {
        method = (tokens[i + 1] || 'GET').toUpperCase()
        i += 2
      } else if (token === '-H' || token === '--header') {
        const headerStr = tokens[i + 1] || ''
        const colonIdx = headerStr.indexOf(':')
        if (colonIdx !== -1) {
          const key = headerStr.slice(0, colonIdx).trim()
          const value = headerStr.slice(colonIdx + 1).trim()
          parsedHeaders.push({ key, value, enabled: true })
        }
        i += 2
      } else if (
        token === '-d' ||
        token === '--data' ||
        token === '--data-raw' ||
        token === '--data-binary' ||
        token === '--data-urlencode'
      ) {
        body = tokens[i + 1] || ''
        if (method === 'GET') {
          method = 'POST'
        }
        i += 2
      } else if (token.startsWith('-')) {
        // Skip flags/options we don't map
        i++
      } else {
        // Assume positional URL
        if (!url) {
          url = token
        }
        i++
      }
    }

    if (!url) {
      parseError.value = '未在命令中找到 URL'
      return
    }

    // Parse query params out of the URL
    const parsedParams: KeyVal[] = []
    let cleanUrl = url
    const qIdx = url.indexOf('?')
    if (qIdx !== -1) {
      cleanUrl = url.slice(0, qIdx)
      const qStr = url.slice(qIdx + 1)
      const pairs = qStr.split('&')
      for (const pair of pairs) {
        const eqIdx = pair.indexOf('=')
        if (eqIdx !== -1) {
          const key = decodeURIComponent(pair.slice(0, eqIdx))
          const value = decodeURIComponent(pair.slice(eqIdx + 1))
          parsedParams.push({ key, value, enabled: true })
        } else if (pair) {
          parsedParams.push({ key: decodeURIComponent(pair), value: '', enabled: true })
        }
      }
    }

    // Update state
    requestMethod.value = method
    requestUrl.value = cleanUrl
    headers.value = parsedHeaders
    queryParams.value = parsedParams
    requestBody.value = body

    rawCurl.value = '' // Clear input on success
  } catch (e: any) {
    parseError.value = `解析失败: ${e.message || e}`
  }
}

// Generate cURL preview from GUI state
const generatedCurl = computed(() => {
  let fullUrl = requestUrl.value
  const activeParams = queryParams.value.filter(p => p.enabled && p.key)
  if (activeParams.length > 0) {
    const qStr = activeParams
      .map(p => `${encodeURIComponent(p.key)}=${encodeURIComponent(p.value)}`)
      .join('&')
    if (qStr) {
      const separator = fullUrl.includes('?') ? '&' : '?'
      fullUrl += separator + qStr
    }
  }

  let cmd = `curl -X ${requestMethod.value} "${fullUrl}"`
  for (const h of headers.value) {
    if (h.enabled && h.key) {
      cmd += ` \\\n  -H "${h.key}: ${h.value.replace(/"/g, '\\"')}"`
    }
  }
  if (requestBody.value && ['POST', 'PUT', 'PATCH', 'DELETE'].includes(requestMethod.value)) {
    cmd += ` \\\n  --data-raw '${requestBody.value.replace(/'/g, "'\\''")}'`
  }
  return cmd
})

// Sync URL input updates to Query parameters list
const syncUrlToParams = () => {
  const url = requestUrl.value
  const qIdx = url.indexOf('?')
  if (qIdx !== -1) {
    const qStr = url.slice(qIdx + 1)
    requestUrl.value = url.slice(0, qIdx)
    
    const pairs = qStr.split('&')
    for (const pair of pairs) {
      const eqIdx = pair.indexOf('=')
      if (eqIdx !== -1) {
        const key = decodeURIComponent(pair.slice(0, eqIdx))
        const value = decodeURIComponent(pair.slice(eqIdx + 1))
        queryParams.value.push({ key, value, enabled: true })
      } else if (pair) {
        queryParams.value.push({ key: decodeURIComponent(pair), value: '', enabled: true })
      }
    }
  }
}

// Add/Remove list items
const addHeader = () => headers.value.push({ key: '', value: '', enabled: true })
const removeHeader = (idx: number) => headers.value.splice(idx, 1)

const addParam = () => queryParams.value.push({ key: '', value: '', enabled: true })
const removeParam = (idx: number) => queryParams.value.splice(idx, 1)

// Try to pretty-print JSON request body
const formatJsonBody = () => {
  try {
    const parsed = JSON.parse(requestBody.value)
    requestBody.value = JSON.stringify(parsed, null, 2)
  } catch (e) {
    // Keep raw text if not valid JSON
  }
}

// Run the request via Rust curl
const executeRequest = async () => {
  isSending.value = true
  hasResponse.value = false
  responseStatus.value = 0
  responseTime.value = 0
  responseHeaders.value = []
  responseBody.value = ''
  curlStderr.value = ''

  try {
    const args: string[] = []
    
    // Silent mode + include headers
    args.push('-s')
    args.push('-i')

    // Request Method
    args.push('-X')
    args.push(requestMethod.value)

    // Write-out metadata marker at the end
    args.push('-w')
    args.push('\n===METADATA===\n%{http_code}\n%{time_total}')

    // Add Headers
    for (const h of headers.value) {
      if (h.enabled && h.key) {
        args.push('-H')
        args.push(`${h.key}: ${h.value}`)
      }
    }

    // Add Body
    if (['POST', 'PUT', 'PATCH', 'DELETE'].includes(requestMethod.value) && requestBody.value) {
      args.push('--data-raw')
      args.push(requestBody.value)
    }

    // Full URL
    let fullUrl = requestUrl.value
    const activeParams = queryParams.value.filter(p => p.enabled && p.key)
    if (activeParams.length > 0) {
      const qStr = activeParams
        .map(p => `${encodeURIComponent(p.key)}=${encodeURIComponent(p.value)}`)
        .join('&')
      if (qStr) {
        const separator = fullUrl.includes('?') ? '&' : '?'
        fullUrl += separator + qStr
      }
    }
    args.push(fullUrl)

    // Invoke Rust command
    const res = await invoke<{ stdout: string; stderr: string; status: number }>('execute_curl', { args })

    curlStderr.value = res.stderr

    const stdout = res.stdout
    const metaMarker = '\n===METADATA===\n'
    const metaIdx = stdout.lastIndexOf(metaMarker)
    
    let responseData = stdout
    let statusCode = 0
    let duration = 0

    if (metaIdx !== -1) {
      responseData = stdout.slice(0, metaIdx)
      const metaStr = stdout.slice(metaIdx + metaMarker.length)
      const metaLines = metaStr.trim().split('\n')
      statusCode = parseInt(metaLines[0], 10) || 0
      duration = Math.round((parseFloat(metaLines[1]) || 0) * 1000)
    }

    responseStatus.value = statusCode
    responseTime.value = duration

    // Extract headers vs body
    let headerPart = ''
    let bodyPart = ''

    const doubleNewlineIdx = responseData.indexOf('\r\n\r\n')
    if (doubleNewlineIdx !== -1) {
      headerPart = responseData.slice(0, doubleNewlineIdx)
      bodyPart = responseData.slice(doubleNewlineIdx + 4)
    } else {
      const singleDoubleNewline = responseData.indexOf('\n\n')
      if (singleDoubleNewline !== -1) {
        headerPart = responseData.slice(0, singleDoubleNewline)
        bodyPart = responseData.slice(singleDoubleNewline + 2)
      } else {
        bodyPart = responseData
      }
    }

    responseHeaders.value = headerPart
      .split(/\r?\n/)
      .map(line => line.trim())
      .filter(line => line.length > 0)

    // Try JSON formatting for response body
    try {
      const jsonParsed = JSON.parse(bodyPart)
      responseBody.value = JSON.stringify(jsonParsed, null, 2)
    } catch {
      responseBody.value = bodyPart
    }

    hasResponse.value = true
  } catch (e: any) {
    responseStatus.value = -1
    responseBody.value = `运行出错: ${e.message || e}`
    hasResponse.value = true
  } finally {
    isSending.value = false
  }
}

// Helper to determine status color
const statusClass = computed(() => {
  const code = responseStatus.value
  if (code >= 200 && code < 300) return 'text-emerald-600 bg-emerald-50 border-emerald-200'
  if (code >= 300 && code < 400) return 'text-amber-600 bg-amber-50 border-amber-200'
  if (code >= 400) return 'text-rose-600 bg-rose-50 border-rose-200'
  return 'text-slate-600 bg-slate-50 border-slate-200'
})
</script>

<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center gap-3 border-b border-slate-200/60 pb-4">
      <div class="w-10 h-10 bg-primary-100 rounded-xl flex items-center justify-center text-primary-600">
        <Terminal class="w-5 h-5" />
      </div>
      <div>
        <h2 class="text-xl font-bold text-slate-800">Curl 执行器</h2>
        <p class="text-sm text-slate-500">粘贴并解析 cURL 命令，可视化微调各项参数后一键发出请求</p>
      </div>
    </div>

    <!-- Paste Import Section -->
    <div class="bg-slate-50 rounded-2xl border border-slate-200/50 p-4 space-y-3">
      <div class="flex items-center justify-between">
        <span class="text-sm font-semibold text-slate-700 flex items-center gap-1.5">
          <Terminal class="w-4 h-4 text-slate-500" />
          导入 cURL 命令
        </span>
        <button 
          @click="parseRawCurl"
          class="px-3.5 py-1.5 bg-primary-600 hover:bg-primary-700 text-white font-semibold text-xs rounded-lg transition-colors flex items-center gap-1 shadow-sm shadow-primary-500/10"
        >
          解析命令
        </button>
      </div>
      <textarea
        v-model="rawCurl"
        placeholder="在此粘贴 curl 'http://...' -H '...' 等命令"
        class="w-full h-20 px-3.5 py-2.5 bg-white border border-slate-200 rounded-xl text-slate-800 placeholder-slate-400 focus:outline-none focus:border-primary-400 font-mono text-xs transition-colors resize-none"
      ></textarea>
      <div v-if="parseError" class="text-xs text-rose-500 flex items-center gap-1">
        <AlertCircle class="w-3.5 h-3.5" />
        {{ parseError }}
      </div>
    </div>

    <!-- GUI Editor Section -->
    <div class="space-y-4">
      <!-- Method and URL bar -->
      <div class="flex gap-2">
        <select
          v-model="requestMethod"
          class="px-3 bg-white border border-slate-200 rounded-xl font-bold text-slate-700 focus:outline-none focus:border-primary-400 text-sm cursor-pointer"
        >
          <option>GET</option>
          <option>POST</option>
          <option>PUT</option>
          <option>DELETE</option>
          <option>PATCH</option>
          <option>OPTIONS</option>
          <option>HEAD</option>
        </select>
        <input
          v-model="requestUrl"
          @blur="syncUrlToParams"
          placeholder="请输入请求 URL"
          type="text"
          class="flex-1 px-4 py-2.5 bg-white border border-slate-200 rounded-xl text-slate-800 placeholder-slate-400 focus:outline-none focus:border-primary-400 text-sm transition-colors"
        />
        <button
          @click="executeRequest"
          :disabled="isSending"
          class="px-5 bg-primary-600 hover:bg-primary-700 disabled:bg-primary-400 text-white font-bold rounded-xl transition-colors flex items-center gap-1.5 shadow-md shadow-primary-500/10 text-sm"
        >
          <Play v-if="!isSending" class="w-4 h-4 fill-white" />
          <RefreshCw v-else class="w-4 h-4 animate-spin" />
          发送
        </button>
      </div>

      <!-- Tab Selectors -->
      <div class="flex border-b border-slate-200/60">
        <button 
          @click="activeTab = 'params'"
          :class="['px-4 py-2 border-b-2 font-semibold text-xs transition-colors flex items-center gap-1', 
            activeTab === 'params' ? 'border-primary-500 text-primary-600' : 'border-transparent text-slate-500 hover:text-slate-800']"
        >
          <Globe class="w-3.5 h-3.5" />
          Query 参数 ({{ queryParams.length }})
        </button>
        <button 
          @click="activeTab = 'headers'"
          :class="['px-4 py-2 border-b-2 font-semibold text-xs transition-colors flex items-center gap-1', 
            activeTab === 'headers' ? 'border-primary-500 text-primary-600' : 'border-transparent text-slate-500 hover:text-slate-800']"
        >
          <Heading class="w-3.5 h-3.5" />
          Headers ({{ headers.length }})
        </button>
        <button 
          @click="activeTab = 'body'"
          :class="['px-4 py-2 border-b-2 font-semibold text-xs transition-colors flex items-center gap-1', 
            activeTab === 'body' ? 'border-primary-500 text-primary-600' : 'border-transparent text-slate-500 hover:text-slate-800']"
        >
          <FileText class="w-3.5 h-3.5" />
          Body
        </button>
      </div>

      <!-- Tab Content panels -->
      <div class="bg-slate-50/50 p-4 rounded-2xl border border-slate-200/50 min-h-[160px]">
        <!-- Query Params Tab -->
        <div v-if="activeTab === 'params'" class="space-y-2">
          <div class="flex items-center justify-between mb-2">
            <span class="text-xs font-semibold text-slate-500">编辑 URL Query 参数</span>
            <button @click="addParam" class="flex items-center gap-0.5 text-xs text-primary-600 hover:text-primary-700 font-bold">
              <Plus class="w-3.5 h-3.5" /> 添加
            </button>
          </div>

          <div v-if="queryParams.length === 0" class="text-xs text-slate-400 text-center py-6">
            无 Query 参数
          </div>

          <div v-else class="space-y-2">
            <div v-for="(p, idx) in queryParams" :key="idx" class="flex gap-2 items-center">
              <input type="checkbox" v-model="p.enabled" class="rounded border-slate-300 text-primary-600 focus:ring-primary-500" />
              <input v-model="p.key" placeholder="参数名" type="text" class="w-1/3 px-3 py-1.5 bg-white border border-slate-200 rounded-lg text-xs focus:outline-none focus:border-primary-400" />
              <input v-model="p.value" placeholder="值" type="text" class="flex-1 px-3 py-1.5 bg-white border border-slate-200 rounded-lg text-xs focus:outline-none focus:border-primary-400" />
              <button @click="removeParam(idx)" class="p-1.5 text-slate-400 hover:text-rose-500 rounded transition-colors">
                <Trash2 class="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>

        <!-- Headers Tab -->
        <div v-if="activeTab === 'headers'" class="space-y-2">
          <div class="flex items-center justify-between mb-2">
            <span class="text-xs font-semibold text-slate-500">配置 HTTP 请求头</span>
            <button @click="addHeader" class="flex items-center gap-0.5 text-xs text-primary-600 hover:text-primary-700 font-bold">
              <Plus class="w-3.5 h-3.5" /> 添加
            </button>
          </div>

          <div v-if="headers.length === 0" class="text-xs text-slate-400 text-center py-6">
            无 Headers 配置
          </div>

          <div v-else class="space-y-2">
            <div v-for="(h, idx) in headers" :key="idx" class="flex gap-2 items-center">
              <input type="checkbox" v-model="h.enabled" class="rounded border-slate-300 text-primary-600 focus:ring-primary-500" />
              <input v-model="h.key" placeholder="Header 名" type="text" class="w-1/3 px-3 py-1.5 bg-white border border-slate-200 rounded-lg text-xs focus:outline-none focus:border-primary-400" />
              <input v-model="h.value" placeholder="值" type="text" class="flex-1 px-3 py-1.5 bg-white border border-slate-200 rounded-lg text-xs focus:outline-none focus:border-primary-400" />
              <button @click="removeHeader(idx)" class="p-1.5 text-slate-400 hover:text-rose-500 rounded transition-colors">
                <Trash2 class="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>

        <!-- Body Tab -->
        <div v-if="activeTab === 'body'" class="space-y-3">
          <div class="flex items-center justify-between">
            <span class="text-xs font-semibold text-slate-500">请求体 (Request Body)</span>
            <button @click="formatJsonBody" class="text-xs text-primary-600 hover:text-primary-700 font-semibold border border-primary-200 hover:bg-primary-50 px-2.5 py-1 rounded-lg transition-colors">
              格式化 JSON
            </button>
          </div>
          <textarea
            v-model="requestBody"
            placeholder="在此处输入请求正文（如果是 POST/PUT 等请求，会自动添加数据传参）"
            class="w-full h-32 px-3.5 py-2.5 bg-white border border-slate-200 rounded-xl text-slate-800 placeholder-slate-400 focus:outline-none focus:border-primary-400 font-mono text-xs transition-colors"
          ></textarea>
        </div>
      </div>
    </div>

    <!-- Reconstructed cURL Output Preview -->
    <div class="bg-slate-900 rounded-2xl p-4 text-white relative">
      <div class="flex items-center justify-between mb-2">
        <span class="text-xs font-semibold text-slate-400">对应生成的 cURL 命令行</span>
        <button
          @click="triggerCopy(generatedCurl, 'cmd')"
          class="p-1.5 rounded-lg bg-slate-800 text-slate-400 hover:text-white transition-colors"
        >
          <Check v-if="copiedType === 'cmd'" class="w-4 h-4 text-emerald-400" />
          <Copy v-else class="w-4 h-4" />
        </button>
      </div>
      <pre class="font-mono text-xs text-sky-400 overflow-x-auto whitespace-pre-wrap leading-relaxed max-h-32">{{ generatedCurl }}</pre>
    </div>

    <!-- Response Section -->
    <div v-if="hasResponse" class="border-t border-slate-200/60 pt-6 space-y-4">
      <div class="flex items-center gap-3">
        <h3 class="text-base font-bold text-slate-800">响应结果</h3>
        <!-- Status Code Badge -->
        <span :class="['px-2.5 py-1 rounded-lg border text-xs font-bold font-mono shadow-sm', statusClass]">
          HTTP {{ responseStatus }}
        </span>
        <!-- Time Badge -->
        <span class="text-xs text-slate-500 font-mono bg-slate-100 px-2.5 py-1 rounded-lg border border-slate-200">
          耗时: {{ responseTime }}ms
        </span>
      </div>

      <!-- Output Tabs Grid -->
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <!-- Body Panel -->
        <div class="border border-slate-200/60 rounded-2xl bg-white overflow-hidden shadow-sm flex flex-col h-[320px]">
          <div class="px-4 py-3 bg-slate-50 border-b border-slate-200/60 flex items-center justify-between">
            <span class="text-xs font-bold text-slate-700">Response Body</span>
            <button
              @click="triggerCopy(responseBody, 'resp')"
              class="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 transition-colors"
            >
              <Check v-if="copiedType === 'resp'" class="w-4.5 h-4.5 text-emerald-500" />
              <Copy v-else class="w-4.5 h-4.5" />
            </button>
          </div>
          <textarea
            readonly
            v-model="responseBody"
            class="flex-1 w-full p-4 font-mono text-xs text-slate-800 bg-white border-0 focus:ring-0 resize-none overflow-y-auto outline-none"
          ></textarea>
        </div>

        <!-- Headers and Errors Panel -->
        <div class="border border-slate-200/60 rounded-2xl bg-white overflow-hidden shadow-sm flex flex-col h-[320px]">
          <div class="px-4 py-3 bg-slate-50 border-b border-slate-200/60 flex items-center justify-between">
            <span class="text-xs font-bold text-slate-700">Response Headers / Logs</span>
            <button
              @click="triggerCopy(responseHeaders.join('\n') + '\n\n' + curlStderr, 'headers')"
              class="p-1.5 rounded-lg text-slate-400 hover:text-slate-700 transition-colors"
            >
              <Check v-if="copiedType === 'headers'" class="w-4.5 h-4.5 text-emerald-500" />
              <Copy v-else class="w-4.5 h-4.5" />
            </button>
          </div>
          <div class="flex-1 p-4 font-mono text-xs space-y-3 overflow-y-auto select-text">
            <!-- Headers List -->
            <div v-if="responseHeaders.length > 0" class="space-y-1">
              <div v-for="(h, idx) in responseHeaders" :key="idx" class="text-slate-700 leading-normal">
                {{ h }}
              </div>
            </div>
            <!-- Stderr Logs -->
            <div v-if="curlStderr" class="border-t border-slate-100 pt-3">
              <div class="text-rose-500 font-bold mb-1 flex items-center gap-1">
                <AlertCircle class="w-3.5 h-3.5" /> Curl 日志 (Stderr)
              </div>
              <div class="text-slate-500 whitespace-pre-wrap leading-relaxed">
                {{ curlStderr }}
              </div>
            </div>
            <div v-if="responseHeaders.length === 0 && !curlStderr" class="text-slate-400 text-center py-10">
              无响应标头
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* Standard checkbox override */
input[type="checkbox"] {
  width: 1rem;
  height: 1rem;
  cursor: pointer;
}
</style>
