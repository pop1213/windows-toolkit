<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Play, Activity, CheckCircle, XCircle } from 'lucide-vue-next'

const host = ref('114.114.114.114')
const port = ref<number>(80)

const pingResult = ref('')
const isPinging = ref(false)
let unlistenPing: (() => void) | null = null

onMounted(async () => {
  const unlisten = await listen<string>('ping-output', (event) => {
    pingResult.value += event.payload
  })
  unlistenPing = unlisten
})

onUnmounted(() => {
  if (unlistenPing) unlistenPing()
})

const portResult = ref<'none' | 'open' | 'closed'>('none')
const isCheckingPort = ref(false)

const handlePing = async () => {
  if (!host.value) return
  isPinging.value = true
  pingResult.value = 'Ping 正在执行中...\n'
  try {
    await invoke('ping_host', { host: host.value })
  } catch (e: any) {
    if (e !== 'killed') {
      pingResult.value += `\nPing 失败: ${e}`
    }
  } finally {
    isPinging.value = false
  }
}

const stopPing = async () => {
  await invoke('stop_ping')
  pingResult.value += '\n[已手动终止]'
}

const handlePortCheck = async () => {
  if (!host.value || !port.value) return
  isCheckingPort.value = true
  portResult.value = 'none'
  try {
    const isOpen = await invoke<boolean>('check_port', { host: host.value, port: Number(port.value) })
    portResult.value = isOpen ? 'open' : 'closed'
  } catch (e) {
    portResult.value = 'closed'
  } finally {
    isCheckingPort.value = false
  }
}
</script>

<template>
  <div class="space-y-8">
    
    <!-- ICMP Ping 模块 -->
    <div class="bg-slate-50 border border-slate-200 rounded-2xl p-6">
      <div class="flex items-center gap-2 mb-4 text-slate-800">
        <Activity class="w-5 h-5 text-primary-600" />
        <h2 class="text-lg font-bold">ICMP Ping 测试</h2>
      </div>
      
      <div class="flex gap-4 mb-4">
        <input 
          v-model="host" 
          type="text" 
          placeholder="输入域名或 IP 地址" 
          class="flex-1 px-4 py-2.5 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all"
        />
        <button 
          @click="handlePing" 
          :disabled="isPinging || !host"
          class="flex items-center gap-2 bg-primary-600 hover:bg-primary-700 text-white px-6 py-2.5 rounded-xl font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          <Play class="w-4 h-4" />
          {{ isPinging ? '测试中...' : '开始 Ping' }}
        </button>
        <button 
          v-if="isPinging"
          @click="stopPing"
          class="flex items-center gap-2 bg-red-600 hover:bg-red-700 text-white px-6 py-2.5 rounded-xl font-medium transition-colors"
        >
          <XCircle class="w-4 h-4" />
          终止
        </button>
      </div>
      
      <textarea
        v-if="pingResult"
        readonly
        class="w-full h-48 bg-[#0f172a] text-[#4ade80] font-mono text-sm p-4 rounded-xl border-none outline-none resize-none"
        :value="pingResult"
      ></textarea>
    </div>

    <!-- 端口检测模块 -->
    <div class="bg-slate-50 border border-slate-200 rounded-2xl p-6">
      <div class="flex items-center gap-2 mb-4 text-slate-800">
        <Activity class="w-5 h-5 text-primary-600" />
        <h2 class="text-lg font-bold">TCP 端口连通性检测</h2>
      </div>
      
      <div class="flex gap-4 items-center">
        <input 
          v-model="host" 
          type="text" 
          placeholder="主机地址" 
          class="flex-1 px-4 py-2.5 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all"
        />
        <span class="text-slate-400 font-bold">:</span>
        <input 
          v-model="port" 
          type="number" 
          placeholder="端口" 
          class="w-32 px-4 py-2.5 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all"
        />
        <button 
          @click="handlePortCheck" 
          :disabled="isCheckingPort || !host || !port"
          class="flex items-center gap-2 bg-primary-600 hover:bg-primary-700 text-white px-6 py-2.5 rounded-xl font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          <Play class="w-4 h-4" />
          测试
        </button>
      </div>
      
      <div v-if="portResult !== 'none'" class="mt-6 p-4 rounded-xl border flex items-center gap-3" :class="portResult === 'open' ? 'bg-green-50 border-green-200 text-green-700' : 'bg-red-50 border-red-200 text-red-700'">
        <CheckCircle v-if="portResult === 'open'" class="w-6 h-6" />
        <XCircle v-else class="w-6 h-6" />
        <span class="font-bold">
          {{ host }}:{{ port }} —— {{ portResult === 'open' ? '端口开放 (连通成功)' : '端口关闭或无法访问 (连通失败)' }}
        </span>
      </div>
    </div>
    
  </div>
</template>
