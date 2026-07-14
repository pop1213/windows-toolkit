<script setup lang="ts">
import { ref } from 'vue'
import * as forge from 'node-forge'
import { KeyRound, Download, Copy, CheckCircle2, ShieldCheck } from 'lucide-vue-next'

const form = ref({
  commonName: 'localhost',
  organization: 'My Company',
  orgUnit: 'IT Dept',
  country: 'CN',
  state: 'Beijing',
  locality: 'Beijing',
  validityDays: 365,
  password: '',
})

const isGenerating = ref(false)
const generatedCert = ref('')
const generatedKey = ref('')
const copied = ref('')

const generateSsl = () => {
  isGenerating.value = true
  generatedCert.value = ''
  generatedKey.value = ''
  
  setTimeout(() => {
    try {
      const keys = forge.pki.rsa.generateKeyPair(2048)
      const cert = forge.pki.createCertificate()
      
      cert.publicKey = keys.publicKey
      cert.serialNumber = '01' + new Date().getTime().toString()
      cert.validity.notBefore = new Date()
      cert.validity.notAfter = new Date()
      cert.validity.notAfter.setDate(cert.validity.notBefore.getDate() + Number(form.value.validityDays))
      
      const attrs = [
        { name: 'commonName', value: form.value.commonName },
        { name: 'countryName', value: form.value.country },
        { shortName: 'ST', value: form.value.state },
        { name: 'localityName', value: form.value.locality },
        { name: 'organizationName', value: form.value.organization },
        { shortName: 'OU', value: form.value.orgUnit }
      ]
      
      cert.setSubject(attrs)
      cert.setIssuer(attrs)
      
      // Add extensions for modern browsers
      cert.setExtensions([{
        name: 'basicConstraints',
        cA: true
      }, {
        name: 'keyUsage',
        keyCertSign: true,
        digitalSignature: true,
        nonRepudiation: true,
        keyEncipherment: true,
        dataEncipherment: true
      }, {
        name: 'extKeyUsage',
        serverAuth: true,
        clientAuth: true,
        codeSigning: true,
        emailProtection: true,
        timeStamping: true
      }, {
        name: 'subjectAltName',
        altNames: [{
          type: 2, // DNS
          value: form.value.commonName
        }]
      }])
      
      // self-sign
      cert.sign(keys.privateKey, forge.md.sha256.create())
      
      generatedCert.value = forge.pki.certificateToPem(cert)
      if (form.value.password && form.value.password.trim() !== '') {
        generatedKey.value = forge.pki.encryptRsaPrivateKey(keys.privateKey, form.value.password)
      } else {
        generatedKey.value = forge.pki.privateKeyToPem(keys.privateKey)
      }
    } catch (e) {
      console.error(e)
      alert("证书生成失败: " + e)
    } finally {
      isGenerating.value = false
    }
  }, 100)
}

const copyToClipboard = async (text: string, type: string) => {
  await navigator.clipboard.writeText(text)
  copied.value = type
  setTimeout(() => copied.value = '', 2000)
}

const downloadFile = (filename: string, content: string) => {
  const blob = new Blob([content], { type: 'text/plain' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = filename
  a.click()
  URL.revokeObjectURL(url)
}
</script>

<template>
  <div class="h-full flex flex-col gap-6">
    <div class="flex items-center gap-3 border-b border-slate-100 pb-4">
      <div class="w-10 h-10 bg-primary-100 text-primary-600 rounded-xl flex items-center justify-center">
        <ShieldCheck class="w-5 h-5" />
      </div>
      <div>
        <h2 class="text-xl font-bold text-slate-800">本地 SSL 证书生成</h2>
        <p class="text-sm text-slate-500">一键生成用于本地开发的自签名证书 (RSA 2048)</p>
      </div>
    </div>
    
    <div class="grid grid-cols-1 md:grid-cols-2 gap-6 items-start">
      
      <!-- Form Panel -->
      <div class="bg-slate-50 rounded-2xl p-5 border border-slate-200">
        <h3 class="text-md font-medium text-slate-800 mb-4 flex items-center gap-2">
          <KeyRound class="w-4 h-4 text-slate-500" />
          证书信息配置
        </h3>
        
        <div class="space-y-4">
          <div>
            <label class="block text-xs font-medium text-slate-500 mb-1">域名 (Common Name)</label>
            <input 
              v-model="form.commonName"
              type="text" 
              class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500 focus:ring-1 focus:ring-primary-500"
              placeholder="e.g. localhost"
            >
          </div>
          
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-medium text-slate-500 mb-1">组织 (Organization)</label>
              <input 
                v-model="form.organization"
                type="text" 
                class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500"
              >
            </div>
            <div>
              <label class="block text-xs font-medium text-slate-500 mb-1">部门 (Org Unit)</label>
              <input 
                v-model="form.orgUnit"
                type="text" 
                class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500"
              >
            </div>
          </div>
          
          <div class="grid grid-cols-3 gap-3">
            <div>
              <label class="block text-xs font-medium text-slate-500 mb-1">国家 (C)</label>
              <input 
                v-model="form.country"
                type="text" 
                maxlength="2"
                class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500 uppercase"
              >
            </div>
            <div>
              <label class="block text-xs font-medium text-slate-500 mb-1">省份 (ST)</label>
              <input 
                v-model="form.state"
                type="text" 
                class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500"
              >
            </div>
            <div>
              <label class="block text-xs font-medium text-slate-500 mb-1">城市 (L)</label>
              <input 
                v-model="form.locality"
                type="text" 
                class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500"
              >
            </div>
          </div>
          
          <div>
            <label class="block text-xs font-medium text-slate-500 mb-1">有效期 (天数)</label>
            <input 
              v-model.number="form.validityDays"
              type="number" 
              class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500"
            >
          </div>
          
          <div>
            <label class="block text-xs font-medium text-slate-500 mb-1">私钥密码 (可选)</label>
            <input 
              v-model="form.password"
              type="password" 
              class="w-full px-3 py-2 bg-white border border-slate-300 rounded-lg text-sm focus:outline-none focus:border-primary-500 focus:ring-1 focus:ring-primary-500"
              placeholder="留空则不加密私钥"
            >
          </div>
          
          <button 
            @click="generateSsl"
            :disabled="isGenerating || !form.commonName"
            class="w-full mt-2 bg-primary-600 hover:bg-primary-700 disabled:bg-slate-300 disabled:cursor-not-allowed text-white py-2.5 rounded-lg text-sm font-medium transition-colors shadow-sm flex items-center justify-center gap-2"
          >
            <ShieldCheck v-if="!isGenerating" class="w-4 h-4" />
            <svg v-else class="animate-spin h-4 w-4 text-white" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            {{ isGenerating ? '正在生成 RSA 密钥...' : '一键生成证书' }}
          </button>
        </div>
      </div>
      
      <!-- Result Panel -->
      <div class="flex flex-col gap-4">
        <!-- Private Key -->
        <div class="bg-slate-800 rounded-2xl p-1 overflow-hidden flex flex-col shadow-inner">
          <div class="flex items-center justify-between px-3 py-2 bg-slate-800 border-b border-slate-700">
            <span class="text-xs font-mono text-slate-300">server.key (Private Key)</span>
            <div class="flex gap-2">
              <button 
                @click="copyToClipboard(generatedKey, 'key')"
                :disabled="!generatedKey"
                class="p-1.5 text-slate-400 hover:text-white hover:bg-slate-700 rounded transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
                title="复制到剪贴板"
              >
                <CheckCircle2 v-if="copied === 'key'" class="w-3.5 h-3.5 text-green-400" />
                <Copy v-else class="w-3.5 h-3.5" />
              </button>
              <button 
                @click="downloadFile('server.key', generatedKey)"
                :disabled="!generatedKey"
                class="p-1.5 text-slate-400 hover:text-white hover:bg-slate-700 rounded transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
                title="下载 .key 文件"
              >
                <Download class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
          <div class="p-3 bg-[#1e293b] flex-1 min-h-[140px] max-h-[160px] overflow-y-auto custom-scrollbar">
            <pre class="text-[10px] leading-relaxed text-slate-300 font-mono whitespace-pre-wrap break-all">{{ generatedKey || '等待生成...' }}</pre>
          </div>
        </div>
        
        <!-- Certificate -->
        <div class="bg-slate-800 rounded-2xl p-1 overflow-hidden flex flex-col shadow-inner">
          <div class="flex items-center justify-between px-3 py-2 bg-slate-800 border-b border-slate-700">
            <span class="text-xs font-mono text-slate-300">server.crt (Certificate)</span>
            <div class="flex gap-2">
              <button 
                @click="copyToClipboard(generatedCert, 'cert')"
                :disabled="!generatedCert"
                class="p-1.5 text-slate-400 hover:text-white hover:bg-slate-700 rounded transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
                title="复制到剪贴板"
              >
                <CheckCircle2 v-if="copied === 'cert'" class="w-3.5 h-3.5 text-green-400" />
                <Copy v-else class="w-3.5 h-3.5" />
              </button>
              <button 
                @click="downloadFile('server.crt', generatedCert)"
                :disabled="!generatedCert"
                class="p-1.5 text-slate-400 hover:text-white hover:bg-slate-700 rounded transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
                title="下载 .crt 文件"
              >
                <Download class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
          <div class="p-3 bg-[#1e293b] flex-1 min-h-[140px] max-h-[160px] overflow-y-auto custom-scrollbar">
            <pre class="text-[10px] leading-relaxed text-slate-300 font-mono whitespace-pre-wrap break-all">{{ generatedCert || '等待生成...' }}</pre>
          </div>
        </div>
      </div>
      
    </div>
  </div>
</template>

<style scoped>
.custom-scrollbar::-webkit-scrollbar {
  width: 6px;
}
.custom-scrollbar::-webkit-scrollbar-track {
  background: transparent;
}
.custom-scrollbar::-webkit-scrollbar-thumb {
  background-color: #334155;
  border-radius: 10px;
}
</style>
