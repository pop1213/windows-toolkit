<script setup lang="ts">
import { ref } from 'vue'
import { QrCode, ScanLine, Network, Settings, Puzzle, ArrowLeft, ShieldCheck, Terminal, Share2 } from 'lucide-vue-next'
import QrGenerator from './components/QrGenerator.vue'
import QrParser from './components/QrParser.vue'
import NetworkCheck from './components/NetworkCheck.vue'
import EnvVars from './components/EnvVars.vue'
import SslGenerator from './components/SslGenerator.vue'
import CurlExecutor from './components/CurlExecutor.vue'
import LanShare from './components/LanShare.vue'
import PluginContainer from './components/PluginContainer.vue'
import PluginsManager from './components/PluginsManager.vue'
import { invoke } from '@tauri-apps/api/core'
import { onMounted } from 'vue'

const currentMenu = ref('home')

interface Tool {
  id: string
  name: string
  icon: any
  desc: string
  isPlugin?: boolean
  pluginMain?: string
}

const tools = ref<Tool[]>([
  { id: 'lan-share', name: '局域网传输', icon: Share2, desc: '手机扫码免流量互传文件' },
  { id: 'qr-gen', name: '二维码生成', icon: QrCode, desc: '快速生成自定义二维码' },
  { id: 'qr-parse', name: '二维码解析', icon: ScanLine, desc: '识别图片或屏幕二维码' },
  { id: 'network', name: '网络检测', icon: Network, desc: '连通性与端口测试' },
  { id: 'ssl-gen', name: 'SSL 证书', icon: ShieldCheck, desc: '本地证书与私钥生成' },
  { id: 'curl-exec', name: 'Curl 执行器', icon: Terminal, desc: '解析、编辑并运行 cURL 命令' },
  { id: 'env-vars', name: '环境变量', icon: Settings, desc: '管理系统与用户变量' },
])


const refreshPlugins = async () => {
  try {
    // Keep only static tools
    tools.value = tools.value.filter(t => !t.isPlugin)
    
    const plugins = await invoke<any[]>('scan_plugins')
    if (plugins && plugins.length > 0) {
      plugins.forEach(p => {
        tools.value.push({
          id: `plugin-${p.id}`,
          name: p.name,
          icon: Puzzle, // Default icon for all plugins
          desc: p.description,
          isPlugin: true,
          pluginMain: p.main
        })
      })
    }
  } catch (e) {
    console.error("Failed to scan plugins:", e)
  }
}

onMounted(() => {
  refreshPlugins()
})

const currentToolName = () => {
  if (currentMenu.value === 'plugins') return '插件管理'
  return tools.value.find(t => t.id === currentMenu.value)?.name || ''
}
const currentPluginMain = () => {
  return tools.value.find(t => t.id === currentMenu.value)?.pluginMain || 'index.html'
}
</script>

<template>
  <div class="h-screen w-full bg-slate-50 text-slate-800 font-sans flex flex-col relative overflow-hidden">
    <!-- Decorative Background Elements -->
    <div class="absolute top-0 right-0 w-[500px] h-[500px] bg-primary-400/10 rounded-full blur-3xl -translate-y-1/2 translate-x-1/3 pointer-events-none"></div>
    <div class="absolute bottom-0 left-0 w-[500px] h-[500px] bg-primary-500/10 rounded-full blur-3xl translate-y-1/3 -translate-x-1/3 pointer-events-none"></div>
    
    <!-- Top Header (Main) -->
    <div v-if="currentMenu === 'home'" class="px-8 pt-12 pb-6 z-10">
      <div class="flex items-center justify-between gap-4 max-w-5xl mx-auto">
        <div class="flex items-center gap-4">
          <div class="w-12 h-12 bg-primary-500 rounded-2xl flex items-center justify-center shadow-lg shadow-primary-500/30 text-white">
            <Settings class="w-7 h-7" />
          </div>
          <div>
            <h1 class="text-3xl font-bold tracking-tight text-slate-800">Windows Toolkit</h1>
            <p class="text-slate-500 mt-1">windows小而美的实用工具合集</p>
          </div>
        </div>
        <button 
          @click="currentMenu = 'plugins'"
          class="flex items-center gap-2 px-4 py-2 bg-white/80 hover:bg-primary-50 hover:text-primary-600 text-slate-600 font-semibold rounded-xl border border-slate-200/60 hover:border-primary-200 transition-all text-sm shadow-sm backdrop-blur-md"
        >
          <Puzzle class="w-4.5 h-4.5" />
          插件管理
        </button>
      </div>
    </div>

    <!-- Top Header (Tool View) -->
    <div v-else class="px-6 py-4 border-b border-slate-200/60 bg-white/50 backdrop-blur-md z-10 flex items-center gap-4">
      <button 
        @click="currentMenu = 'home'"
        class="w-10 h-10 flex items-center justify-center rounded-full hover:bg-slate-200/50 text-slate-600 transition-colors"
      >
        <ArrowLeft class="w-5 h-5" />
      </button>
      <h1 class="text-xl font-bold text-slate-800">{{ currentToolName() }}</h1>
    </div>
    
    <!-- Main Content Area -->
    <div class="flex-1 overflow-y-auto z-10 p-6">
      
      <!-- Grid Dashboard -->
      <div v-if="currentMenu === 'home'" class="max-w-5xl mx-auto grid grid-cols-2 md:grid-cols-3 gap-6">
        <button
          v-for="tool in tools"
          :key="tool.id"
          @click="currentMenu = tool.id"
          class="group flex flex-col items-center justify-center p-8 bg-white/70 backdrop-blur-md border border-slate-200/60 rounded-3xl shadow-sm hover:shadow-xl hover:shadow-primary-500/10 hover:border-primary-300 transition-all duration-300 transform hover:-translate-y-1 text-left relative"
        >
          <!-- Plugin Badge -->
          <div v-if="tool.isPlugin" class="absolute top-4 right-4 bg-primary-100 text-primary-600 text-[10px] font-bold px-2 py-0.5 rounded-full uppercase tracking-wider">
            Plugin
          </div>
          
          <div class="w-20 h-20 rounded-2xl bg-slate-50 group-hover:bg-primary-50 flex items-center justify-center mb-6 transition-colors duration-300 text-slate-600 group-hover:text-primary-600 shadow-sm border border-slate-100 group-hover:border-primary-200">
            <component :is="tool.icon" class="w-10 h-10" />
          </div>
          <h2 class="text-xl font-bold text-slate-800 mb-2 group-hover:text-primary-600 transition-colors">{{ tool.name }}</h2>
          <p class="text-sm text-slate-500 text-center">{{ tool.desc }}</p>
        </button>
      </div>

      <!-- Tool Views -->
      <div v-else class="max-w-4xl mx-auto bg-white/80 backdrop-blur-md border border-slate-200/60 shadow-sm rounded-2xl p-6 min-h-[500px]">
        <LanShare v-if="currentMenu === 'lan-share'" />
        <QrGenerator v-else-if="currentMenu === 'qr-gen'" />
        <QrParser v-else-if="currentMenu === 'qr-parse'" />
        <NetworkCheck v-else-if="currentMenu === 'network'" />
        <SslGenerator v-else-if="currentMenu === 'ssl-gen'" />
        <EnvVars v-else-if="currentMenu === 'env-vars'" />
        <CurlExecutor v-else-if="currentMenu === 'curl-exec'" />
        <PluginsManager v-else-if="currentMenu === 'plugins'" @refresh-plugins="refreshPlugins" />

        
        <PluginContainer 
          v-else-if="currentMenu.startsWith('plugin-')" 
          :pluginId="currentMenu.replace('plugin-', '')" 
          :mainFile="currentPluginMain()" 
        />
        
        <div v-else>
          <div class="text-slate-500">该工具尚在开发中...</div>
        </div>
      </div>

    </div>
  </div>
</template>

<style scoped>
/* Scoped styles if needed */
</style>