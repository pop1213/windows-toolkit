<script setup lang="ts">
import { ref } from 'vue'
import jsQR from 'jsqr'
import { UploadCloud, Copy, Check } from 'lucide-vue-next'
import { useClipboard } from '@vueuse/core'

const isDragging = ref(false)
const parsedResult = ref('')
const errorMsg = ref('')

const { copy, copied } = useClipboard()
const fileInput = ref<HTMLInputElement | null>(null)

const processImage = (file: File) => {
  if (!file.type.startsWith('image/')) {
    errorMsg.value = '请上传图片文件！'
    parsedResult.value = ''
    return
  }

  errorMsg.value = ''
  const reader = new FileReader()
  
  reader.onload = (e) => {
    const img = new Image()
    img.onload = () => {
      const canvas = document.createElement('canvas')
      canvas.width = img.width
      canvas.height = img.height
      const ctx = canvas.getContext('2d')
      if (!ctx) return
      
      ctx.drawImage(img, 0, 0, img.width, img.height)
      const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
      
      const code = jsQR(imageData.data, imageData.width, imageData.height)
      
      if (code) {
        parsedResult.value = code.data
        errorMsg.value = ''
      } else {
        parsedResult.value = ''
        errorMsg.value = '未能识别出二维码，请尝试其他图片。'
      }
    }
    img.src = e.target?.result as string
  }
  
  reader.readAsDataURL(file)
}

const handleDrop = (e: DragEvent) => {
  isDragging.value = false
  const file = e.dataTransfer?.files[0]
  if (file) {
    processImage(file)
  }
}

const handleFileSelect = (e: Event) => {
  const target = e.target as HTMLInputElement
  const file = target.files?.[0]
  if (file) {
    processImage(file)
  }
}

const handlePaste = (e: ClipboardEvent) => {
  const items = e.clipboardData?.items
  if (items) {
    for (const item of items) {
      if (item.type.startsWith('image/')) {
        const file = item.getAsFile()
        if (file) {
          processImage(file)
          return
        }
      }
    }
  }
}

const readFromClipboard = async () => {
  try {
    const clipboardItems = await navigator.clipboard.read()
    for (const clipboardItem of clipboardItems) {
      for (const type of clipboardItem.types) {
        if (type.startsWith('image/')) {
          const blob = await clipboardItem.getType(type)
          const file = new File([blob], 'clipboard_image.png', { type })
          processImage(file)
          return
        }
      }
    }
    errorMsg.value = '剪贴板中没有图片内容'
    parsedResult.value = ''
  } catch (err) {
    errorMsg.value = '无法读取剪贴板，请尝试直接按 Ctrl+V 粘贴'
    parsedResult.value = ''
  }
}

const scanScreen = async () => {
  errorMsg.value = '请选择要扫描的屏幕...'
  parsedResult.value = ''
  try {
    const stream = await navigator.mediaDevices.getDisplayMedia({
      video: { displaySurface: "monitor" }
    })
    
    const video = document.createElement('video')
    video.srcObject = stream
    
    // Wait for video to load and start playing
    await new Promise((resolve) => {
      video.onloadedmetadata = () => {
        video.play().then(resolve)
      }
    })
    
    const canvas = document.createElement('canvas')
    canvas.width = video.videoWidth
    canvas.height = video.videoHeight
    const ctx = canvas.getContext('2d')
    if (!ctx) return
    
    ctx.drawImage(video, 0, 0, canvas.width, canvas.height)
    
    // Stop all tracks to end screen sharing
    stream.getTracks().forEach(track => track.stop())
    
    const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height)
    const code = jsQR(imageData.data, imageData.width, imageData.height)
    
    if (code) {
      parsedResult.value = code.data
      errorMsg.value = ''
    } else {
      errorMsg.value = '自动扫描完成：当前屏幕中未发现二维码'
    }
  } catch (err) {
    errorMsg.value = `扫描取消或失败`
  }
}

import { onMounted, onUnmounted } from 'vue'

onMounted(() => {
  window.addEventListener('paste', handlePaste)
})

onUnmounted(() => {
  window.removeEventListener('paste', handlePaste)
})
</script>

<template>
  <div class="space-y-6">
    <div
      class="border-2 border-dashed rounded-2xl p-12 transition-all duration-200 flex flex-col items-center justify-center cursor-pointer"
      :class="isDragging ? 'border-primary-500 bg-primary-50' : 'border-slate-300 bg-slate-50 hover:bg-slate-100 hover:border-slate-400'"
      @dragover.prevent="isDragging = true"
      @dragleave.prevent="isDragging = false"
      @drop.prevent="handleDrop"
      @click="fileInput?.click()"
    >
      <input 
        type="file" 
        ref="fileInput" 
        class="hidden" 
        accept="image/*"
        @change="handleFileSelect"
      />
      <div class="w-16 h-16 bg-white rounded-full flex items-center justify-center shadow-sm mb-4 text-primary-500">
        <UploadCloud class="w-8 h-8" />
      </div>
      <h3 class="text-lg font-medium text-slate-800 mb-1">点击、拖拽，或直接 Ctrl+V 粘贴截图</h3>
      <p class="text-sm text-slate-500 mb-6">支持包含二维码的 PNG, JPG 等图片格式</p>
      
      <div class="flex gap-4">
        <button 
          @click.stop="scanScreen"
          class="flex items-center gap-2 bg-primary-600 hover:bg-primary-700 text-white px-5 py-2.5 rounded-lg text-sm font-medium transition-colors shadow-sm"
        >
          <UploadCloud class="w-4 h-4" />
          全屏一键扫描
        </button>
        <button 
          @click.stop="readFromClipboard"
          class="flex items-center gap-2 bg-white border border-slate-300 hover:bg-slate-50 text-slate-700 px-5 py-2.5 rounded-lg text-sm font-medium transition-colors shadow-sm"
        >
          <Copy class="w-4 h-4" />
          读取剪贴板
        </button>
      </div>
    </div>
    
    <div v-if="errorMsg" class="p-4 bg-red-50 text-red-600 rounded-xl text-sm font-medium border border-red-100">
      {{ errorMsg }}
    </div>
    
    <div v-if="parsedResult" class="bg-white border border-slate-200 rounded-2xl overflow-hidden shadow-sm">
      <div class="bg-slate-50 px-4 py-3 border-b border-slate-200 flex items-center justify-between">
        <span class="font-medium text-slate-700">解析结果</span>
        <button
          @click="copy(parsedResult)"
          class="flex items-center gap-1.5 text-sm font-medium px-3 py-1.5 rounded-lg transition-colors"
          :class="copied ? 'text-primary-600 bg-primary-50' : 'text-slate-600 hover:bg-slate-200'"
        >
          <component :is="copied ? Check : Copy" class="w-4 h-4" />
          {{ copied ? '已复制' : '复制' }}
        </button>
      </div>
      <div class="p-4">
        <textarea
          readonly
          class="w-full h-32 resize-none outline-none text-slate-700 bg-transparent"
          :value="parsedResult"
        ></textarea>
      </div>
    </div>
  </div>
</template>
