<script setup lang="ts">
import { ref } from 'vue'
import QrcodeVue from 'qrcode.vue'
import { Download, Copy, Check } from 'lucide-vue-next'
import { useClipboard } from '@vueuse/core'

const text = ref('https://github.com/tauri-apps/tauri')
const size = ref(200)
const level = ref<'L' | 'M' | 'Q' | 'H'>('M')
const qrCodeContainer = ref<HTMLElement | null>(null)

const { copy, copied } = useClipboard()

const downloadQrCode = () => {
  if (!qrCodeContainer.value) return
  const canvas = qrCodeContainer.value.querySelector('canvas')
  if (!canvas) return
  
  const url = canvas.toDataURL('image/png')
  const link = document.createElement('a')
  link.download = 'qrcode.png'
  link.href = url
  link.click()
}
</script>

<template>
  <div class="flex flex-col md:flex-row gap-8">
    <div class="flex-1 space-y-6">
      <div>
        <label class="block text-sm font-medium text-slate-700 mb-2">二维码内容</label>
        <textarea
          v-model="text"
          rows="4"
          class="w-full px-4 py-3 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all resize-none"
          placeholder="请输入文本、链接等内容..."
        ></textarea>
      </div>
      
      <div class="grid grid-cols-2 gap-4">
        <div>
          <label class="block text-sm font-medium text-slate-700 mb-2">尺寸大小 (px)</label>
          <input
            type="number"
            v-model="size"
            min="100"
            max="1000"
            class="w-full px-4 py-2 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-slate-700 mb-2">容错级别</label>
          <select
            v-model="level"
            class="w-full px-4 py-2 rounded-xl border border-slate-300 focus:border-primary-500 focus:ring-2 focus:ring-primary-200 outline-none transition-all bg-white"
          >
            <option value="L">L (7%)</option>
            <option value="M">M (15%)</option>
            <option value="Q">Q (25%)</option>
            <option value="H">H (30%)</option>
          </select>
        </div>
      </div>
    </div>
    
    <div class="flex flex-col items-center justify-center p-8 bg-slate-50 rounded-2xl border border-slate-200 min-w-[300px]">
      <div 
        ref="qrCodeContainer"
        class="bg-white p-4 rounded-xl shadow-sm mb-6 flex items-center justify-center"
        :style="{ minHeight: size + 32 + 'px', minWidth: size + 32 + 'px' }"
      >
        <QrcodeVue v-if="text" :value="text" :size="size" :level="level" />
        <div v-else class="text-slate-400 text-sm">请输入内容生成二维码</div>
      </div>
      
      <div class="flex gap-3 w-full">
        <button
          @click="downloadQrCode"
          :disabled="!text"
          class="flex-1 flex items-center justify-center gap-2 bg-primary-600 hover:bg-primary-700 text-white px-4 py-2.5 rounded-xl font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          <Download class="w-4 h-4" />
          保存图片
        </button>
        <button
          @click="copy(text)"
          :disabled="!text"
          class="flex items-center justify-center gap-2 bg-white hover:bg-slate-50 text-slate-700 border border-slate-300 px-4 py-2.5 rounded-xl font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          <component :is="copied ? Check : Copy" class="w-4 h-4" :class="copied ? 'text-primary-600' : ''" />
          {{ copied ? '已复制' : '复制内容' }}
        </button>
      </div>
    </div>
  </div>
</template>
