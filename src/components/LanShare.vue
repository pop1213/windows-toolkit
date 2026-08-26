<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import QrcodeVue from 'qrcode.vue'
import { 
  Wifi, 
  Play, 
  Square, 
  FolderOpen, 
  Copy, 
  Check, 
  ExternalLink, 
  RefreshCw, 
  UploadCloud, 
  Smartphone,
  HardDrive,
  CheckCircle2,
  AlertCircle
} from 'lucide-vue-next'
import { useClipboard } from '@vueuse/core'

interface ServerStatus {
  is_running: boolean
  port: number
  share_dir: string
  local_ips: string[]
  upload_count: number
}

interface UploadedFile {
  filename: string
  size: number
  time: string
}

const isRunning = ref(false)
const port = ref(8888)
const localIps = ref<string[]>([])
const selectedIp = ref<string>('')
const shareDir = ref('')
const uploadHistory = ref<UploadedFile[]>([])
const loading = ref(false)
const errorMessage = ref('')

const { copy, copied } = useClipboard()

const serverUrl = computed(() => {
  if (!selectedIp.value) return ''
  return `http://${selectedIp.value}:${port.value}`
})

const formatSize = (bytes: number) => {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i]
}

const fetchStatus = async () => {
  try {
    const status = await invoke<ServerStatus>('get_lan_share_status')
    isRunning.value = status.is_running
    port.value = status.port
    shareDir.value = status.share_dir
    localIps.value = status.local_ips
    
    if (!selectedIp.value && status.local_ips.length > 0) {
      // Pick first non-loopback IP if available
      selectedIp.value = status.local_ips[0]
    }
  } catch (e: any) {
    console.error('Failed to get LAN status', e)
  }
}

const fetchHistory = async () => {
  try {
    const history = await invoke<UploadedFile[]>('get_upload_history')
    uploadHistory.value = history
  } catch (e: any) {
    console.error('Failed to get upload history', e)
  }
}

const startServer = async () => {
  loading.value = true
  errorMessage.value = ''
  try {
    const status = await invoke<ServerStatus>('start_lan_share_server', {
      port: port.value,
      shareDir: shareDir.value || null
    })
    isRunning.value = status.is_running
    shareDir.value = status.share_dir
    localIps.value = status.local_ips
    if (!selectedIp.value && status.local_ips.length > 0) {
      selectedIp.value = status.local_ips[0]
    }
  } catch (e: any) {
    errorMessage.value = e.toString()
  } finally {
    loading.value = false
  }
}

const stopServer = async () => {
  loading.value = true
  errorMessage.value = ''
  try {
    await invoke('stop_lan_share_server')
    isRunning.value = false
  } catch (e: any) {
    errorMessage.value = e.toString()
  } finally {
    loading.value = false
  }
}

const toggleServer = () => {
  if (isRunning.value) {
    stopServer()
  } else {
    startServer()
  }
}

const openFolder = async () => {
  try {
    await invoke('open_lan_share_dir')
  } catch (e: any) {
    console.error('Failed to open directory', e)
  }
}

const copyLink = () => {
  if (serverUrl.value) {
    copy(serverUrl.value)
  }
}

const openInBrowser = () => {
  if (serverUrl.value) {
    window.open(serverUrl.value, '_blank')
  }
}

let timer: any = null

onMounted(() => {
  fetchStatus()
  fetchHistory()
  timer = setInterval(() => {
    if (isRunning.value) {
      fetchStatus()
      fetchHistory()
    }
  }, 3000)
})

onUnmounted(() => {
  if (timer) clearInterval(timer)
})
</script>

<template>
  <div class="space-y-6">
    <!-- Header banner -->
    <div class="flex items-center justify-between pb-4 border-b border-slate-200">
      <div>
        <h2 class="text-2xl font-bold text-slate-800 flex items-center gap-2">
          <Wifi class="w-7 h-7 text-indigo-600" />
          局域网极速传输
        </h2>
        <p class="text-sm text-slate-500 mt-1">
          电脑与手机在同一 Wi-Fi 下扫码免流量互传文件
        </p>
      </div>

      <div class="flex items-center gap-3">
        <button
          @click="toggleServer"
          :disabled="loading"
          :class="[
            'flex items-center gap-2 px-5 py-2.5 rounded-xl font-semibold transition-all shadow-md',
            isRunning
              ? 'bg-rose-500 hover:bg-rose-600 text-white shadow-rose-500/20'
              : 'bg-indigo-600 hover:bg-indigo-700 text-white shadow-indigo-600/20'
          ]"
        >
          <Square v-if="isRunning" class="w-4.5 h-4.5 fill-current" />
          <Play v-else class="w-4.5 h-4.5 fill-current" />
          <span>{{ isRunning ? '停止共享服务' : '开启共享服务' }}</span>
        </button>
      </div>
    </div>

    <!-- Error Alert -->
    <div v-if="errorMessage" class="p-4 bg-rose-50 border border-rose-200 text-rose-700 rounded-xl flex items-center gap-3 text-sm">
      <AlertCircle class="w-5 h-5 flex-shrink-0" />
      <span>{{ errorMessage }}</span>
    </div>

    <!-- Main Grid -->
    <div class="grid grid-cols-1 md:grid-cols-12 gap-6">
      
      <!-- Left Config / Status Column -->
      <div class="md:col-span-7 space-y-6">
        
        <!-- Status & IP Selector Card -->
        <div class="p-6 bg-slate-50 border border-slate-200/80 rounded-2xl space-y-4">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-2 text-sm font-semibold text-slate-700">
              <HardDrive class="w-4 h-4 text-indigo-600" />
              服务状态
            </div>
            <span :class="[
              'inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-bold',
              isRunning ? 'bg-emerald-100 text-emerald-700' : 'bg-slate-200 text-slate-600'
            ]">
              <span :class="['w-2 h-2 rounded-full', isRunning ? 'bg-emerald-500 animate-pulse' : 'bg-slate-400']"></span>
              {{ isRunning ? '服务运行中' : '未启动' }}
            </span>
          </div>

          <!-- Network Adapter IP Dropdown -->
          <div>
            <label class="block text-xs font-medium text-slate-500 mb-1">选择局域网 IP 地址</label>
            <select
              v-model="selectedIp"
              class="w-full px-3.5 py-2.5 bg-white border border-slate-200 rounded-xl text-sm font-mono text-slate-800 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 focus:border-indigo-500"
            >
              <option v-for="ip in localIps" :key="ip" :value="ip">
                {{ ip }}
              </option>
            </select>
          </div>

          <!-- Port Setting -->
          <div>
            <label class="block text-xs font-medium text-slate-500 mb-1">服务端口</label>
            <input
              type="number"
              v-model.number="port"
              :disabled="isRunning"
              class="w-full px-3.5 py-2.5 bg-white border border-slate-200 rounded-xl text-sm font-mono text-slate-800 focus:outline-none focus:ring-2 focus:ring-indigo-500/20 focus:border-indigo-500 disabled:bg-slate-100 disabled:text-slate-500"
            />
          </div>

          <!-- Connection URL Box -->
          <div v-if="isRunning" class="p-3.5 bg-indigo-50/70 border border-indigo-100 rounded-xl flex items-center justify-between gap-3">
            <div class="truncate text-xs font-mono text-indigo-900 font-semibold">
              {{ serverUrl }}
            </div>
            <div class="flex items-center gap-2">
              <button
                @click="copyLink"
                class="p-2 bg-white text-indigo-600 hover:bg-indigo-100 rounded-lg transition-colors border border-indigo-200"
                title="复制连接"
              >
                <Check v-if="copied" class="w-4 h-4 text-emerald-600" />
                <Copy v-else class="w-4 h-4" />
              </button>
              <button
                @click="openInBrowser"
                class="p-2 bg-white text-indigo-600 hover:bg-indigo-100 rounded-lg transition-colors border border-indigo-200"
                title="在浏览器中预览"
              >
                <ExternalLink class="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>

        <!-- Shared Directory Management -->
        <div class="p-6 bg-slate-50 border border-slate-200/80 rounded-2xl space-y-3">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-2 text-sm font-semibold text-slate-700">
              <FolderOpen class="w-4 h-4 text-indigo-600" />
              共享/接收目录
            </div>
            <button
              @click="openFolder"
              class="flex items-center gap-1.5 text-xs text-indigo-600 font-semibold hover:underline"
            >
              在资源管理器中打开
              <ExternalLink class="w-3.5 h-3.5" />
            </button>
          </div>
          <div class="p-3 bg-white border border-slate-200 rounded-xl text-xs font-mono text-slate-600 break-all">
            {{ shareDir || '加载中...' }}
          </div>
          <p class="text-[12px] text-slate-400">
            提示：手机端上传的文件将自动保存至该目录；放到该目录的文件手机端可直接浏览下载。
          </p>
        </div>

      </div>

      <!-- Right Column: QR Code & Mobile Connection -->
      <div class="md:col-span-5 flex flex-col justify-between p-6 bg-slate-50 border border-slate-200/80 rounded-2xl">
        <div class="text-center space-y-2">
          <h3 class="text-base font-bold text-slate-800 flex items-center justify-center gap-2">
            <Smartphone class="w-5 h-5 text-indigo-600" />
            手机扫码连接
          </h3>
          <p class="text-xs text-slate-500">
            请用手机（微信/相机/浏览器）扫描下方二维码
          </p>
        </div>

        <!-- QR Code Canvas Display -->
        <div class="my-6 flex flex-col items-center justify-center">
          <div v-if="isRunning && serverUrl" class="p-4 bg-white rounded-2xl shadow-sm border border-slate-200">
            <QrcodeVue :value="serverUrl" :size="180" level="H" />
          </div>
          <div v-else class="w-48 h-48 bg-slate-200/60 rounded-2xl flex flex-col items-center justify-center text-slate-400 p-4 text-center">
            <Wifi class="w-10 h-10 mb-2 opacity-50" />
            <span class="text-xs">开启共享服务后显示二维码</span>
          </div>
        </div>

        <div class="text-center">
          <span class="inline-flex items-center gap-1 text-[12px] text-slate-400">
            <CheckCircle2 class="w-3.5 h-3.5 text-emerald-500" />
            支持 iOS 与 Android 端任何浏览器访问
          </span>
        </div>
      </div>

    </div>

    <!-- Uploaded Files History Section -->
    <div class="p-6 bg-slate-50 border border-slate-200/80 rounded-2xl space-y-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm font-semibold text-slate-700">
          <UploadCloud class="w-4 h-4 text-indigo-600" />
          手机端上传记录 ({{ uploadHistory.length }})
        </div>
        <button
          @click="fetchHistory"
          class="flex items-center gap-1 text-xs text-slate-500 hover:text-indigo-600 transition-colors"
        >
          <RefreshCw class="w-3.5 h-3.5" />
          刷新记录
        </button>
      </div>

      <div v-if="uploadHistory.length > 0" class="divide-y divide-slate-200/60 max-h-60 overflow-y-auto">
        <div
          v-for="(item, idx) in uploadHistory"
          :key="idx"
          class="py-3 flex items-center justify-between hover:bg-white/60 px-2 rounded-lg transition-colors"
        >
          <div class="flex items-center gap-3 overflow-hidden">
            <div class="w-8 h-8 rounded-lg bg-indigo-100 text-indigo-600 flex items-center justify-center font-bold text-xs flex-shrink-0">
              {{ item.filename.split('.').pop()?.toUpperCase() || 'FILE' }}
            </div>
            <div class="truncate">
              <div class="text-sm font-medium text-slate-800 truncate" :title="item.filename">
                {{ item.filename }}
              </div>
              <div class="text-xs text-slate-400">
                {{ formatSize(item.size) }} • {{ item.time }}
              </div>
            </div>
          </div>
          <span class="text-xs px-2.5 py-1 bg-emerald-50 text-emerald-600 font-semibold rounded-full flex-shrink-0">
            已存电脑
          </span>
        </div>
      </div>

      <div v-else class="py-8 text-center text-xs text-slate-400">
        暂无手机端上传记录
      </div>
    </div>

  </div>
</template>
