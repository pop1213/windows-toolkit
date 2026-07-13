<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const props = defineProps<{
  pluginId: string,
  mainFile: string
}>()

const srcdoc = ref('')

const loadPluginContent = async () => {
  try {
    const html = await invoke<string>('read_plugin_html', { 
      pluginId: props.pluginId, 
      mainFile: props.mainFile 
    })
    srcdoc.value = html
  } catch (e) {
    srcdoc.value = `<div style="padding: 20px; font-family: sans-serif; color: #ef4444;">
      <h3>加载插件失败</h3>
      <p>${e}</p>
    </div>`
  }
}

onMounted(() => {
  loadPluginContent()
})

watch(() => props.pluginId, () => {
  loadPluginContent()
})
</script>

<template>
  <div class="w-full h-full min-h-[500px] flex flex-col">
    <!-- Iframe to load the plugin sandbox -->
    <iframe 
      v-if="srcdoc"
      :srcdoc="srcdoc" 
      class="w-full h-full flex-1 border-0 rounded-xl bg-white shadow-inner"
      sandbox="allow-scripts allow-forms allow-popups"
    ></iframe>
  </div>
</template>
