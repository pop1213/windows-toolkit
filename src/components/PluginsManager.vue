<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { FolderOpen, RefreshCw, Puzzle, CheckCircle2 } from 'lucide-vue-next'

const emit = defineEmits(['refresh-plugins'])

interface Plugin {
  id: string
  name: string
  description: string
  main: string
}

const plugins = ref<Plugin[]>([])
const loading = ref(false)
const message = ref('')

const scanPlugins = async () => {
  loading.value = true
  message.value = ''
  try {
    const res = await invoke<Plugin[]>('scan_plugins')
    plugins.value = res
    emit('refresh-plugins')
    if (res.length === 0) {
      message.value = '未检测到任何已安装的插件。'
    }
  } catch (e: any) {
    message.value = `扫描插件失败: ${e}`
  } finally {
    loading.value = false
  }
}

const openFolder = async () => {
  try {
    await invoke('open_plugins_folder')
  } catch (e: any) {
    alert(`打开文件夹失败: ${e}`)
  }
}

onMounted(() => {
  scanPlugins()
})
</script>

<template>
  <div class="space-y-6">
    <!-- Header Controls -->
    <div class="flex items-center justify-between border-b border-slate-100 pb-4">
      <div>
        <p class="text-sm text-slate-500">通过放置独立网页文件夹动态扩充工具箱功能</p>
      </div>
      <div class="flex gap-3">
        <button 
          @click="openFolder"
          class="flex items-center gap-2 px-4 py-2 bg-slate-100 hover:bg-slate-200 text-slate-700 font-medium rounded-xl transition-colors text-sm"
        >
          <FolderOpen class="w-4 h-4" />
          打开插件目录
        </button>
        <button 
          @click="scanPlugins"
          :disabled="loading"
          class="flex items-center gap-2 px-4 py-2 bg-primary-500 hover:bg-primary-600 text-white font-medium rounded-xl transition-all shadow-md shadow-primary-500/10 text-sm disabled:opacity-50"
        >
          <RefreshCw class="w-4 h-4" :class="{ 'animate-spin': loading }" />
          刷新列表
        </button>
      </div>
    </div>

    <!-- Info Banner -->
    <div class="bg-primary-50/50 border border-primary-100 rounded-2xl p-4 flex gap-3 text-sm text-primary-800">
      <Puzzle class="w-5 h-5 text-primary-500 flex-shrink-0 mt-0.5" />
      <div>
        <span class="font-bold">如何安装新插件？</span>
        <p class="text-primary-600 mt-1">
          点击“打开插件目录”按钮，在此目录下创建一个新的文件夹（如 <code class="bg-primary-100/50 px-1.5 py-0.5 rounded font-mono text-xs">my-plugin</code>），
          放进一个配置好基本信息的 <code class="bg-primary-100/50 px-1.5 py-0.5 rounded font-mono text-xs">manifest.json</code> 并在文件夹内附带网页入口（如 <code class="bg-primary-100/50 px-1.5 py-0.5 rounded font-mono text-xs">index.html</code>）即可。
        </p>
      </div>
    </div>

    <!-- Plugins List -->
    <div v-if="loading" class="flex flex-col items-center justify-center py-12">
      <RefreshCw class="w-8 h-8 text-primary-500 animate-spin mb-3" />
      <span class="text-sm text-slate-500">正在扫描本地插件...</span>
    </div>

    <div v-else-if="plugins.length === 0" class="flex flex-col items-center justify-center py-16 border-2 border-dashed border-slate-200 rounded-2xl text-slate-400">
      <Puzzle class="w-12 h-12 mb-4 text-slate-300" />
      <p class="text-sm font-medium">{{ message || '暂无已安装的插件' }}</p>
      <button 
        @click="openFolder"
        class="mt-4 text-sm text-primary-600 hover:text-primary-700 font-semibold"
      >
        去创建首个插件 &rarr;
      </button>
    </div>

    <div v-else class="grid gap-4">
      <div 
        v-for="plugin in plugins" 
        :key="plugin.id"
        class="flex items-start gap-4 p-5 bg-white border border-slate-200/60 rounded-2xl shadow-sm hover:border-primary-200 transition-all group"
      >
        <div class="w-12 h-12 rounded-xl bg-slate-50 flex items-center justify-center text-slate-400 group-hover:bg-primary-50 group-hover:text-primary-500 transition-colors border border-slate-100">
          <Puzzle class="w-6 h-6" />
        </div>
        <div class="flex-1 min-w-0">
          <div class="flex items-center gap-2">
            <h3 class="font-bold text-slate-800 text-base group-hover:text-primary-600 transition-colors">{{ plugin.name }}</h3>
            <span class="inline-flex items-center gap-1 bg-green-50 text-green-700 text-[10px] font-bold px-2 py-0.5 rounded-full">
              <CheckCircle2 class="w-3 h-3" />
              已装载
            </span>
          </div>
          <p class="text-sm text-slate-500 mt-1 line-clamp-2">{{ plugin.description }}</p>
          <div class="flex gap-4 mt-3 text-xs text-slate-400 font-mono">
            <span>ID: {{ plugin.id }}</span>
            <span>入口: {{ plugin.main }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
