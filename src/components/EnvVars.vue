<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Plus, Trash2, Save, RefreshCw, Edit2, X } from 'lucide-vue-next'

interface EnvVar {
  key: string
  value: string
}

const vars = ref<EnvVar[]>([])
const loading = ref(false)
const editingKey = ref('')
const editValue = ref('')

const newKey = ref('')
const newValue = ref('')
const isAdding = ref(false)

const fetchVars = async () => {
  loading.value = true
  try {
    vars.value = await invoke<EnvVar[]>('get_user_env_vars')
    // 排序
    vars.value.sort((a, b) => a.key.localeCompare(b.key))
  } catch (e) {
    console.error(e)
  } finally {
    loading.value = false
  }
}

const handleDelete = async (key: string) => {
  if (!confirm(`确定删除用户环境变量 [ ${key} ] 吗？\n注意：此操作可能会影响某些程序的运行。`)) return
  try {
    await invoke('delete_user_env_var', { key })
    await fetchVars()
  } catch (e) {
    alert(`删除失败: ${e}`)
  }
}

const startEdit = (v: EnvVar) => {
  editingKey.value = v.key
  editValue.value = v.value
}

const cancelEdit = () => {
  editingKey.value = ''
  editValue.value = ''
}

const handleSave = async (key: string) => {
  try {
    await invoke('set_user_env_var', { key, value: editValue.value })
    editingKey.value = ''
    await fetchVars()
  } catch (e) {
    alert(`保存失败: ${e}`)
  }
}

const handleAdd = async () => {
  if (!newKey.value || !newValue.value) return
  try {
    await invoke('set_user_env_var', { key: newKey.value, value: newValue.value })
    newKey.value = ''
    newValue.value = ''
    isAdding.value = false
    await fetchVars()
  } catch (e) {
    alert(`添加失败: ${e}`)
  }
}

onMounted(() => {
  fetchVars()
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex justify-between items-center mb-6">
      <div class="text-sm text-slate-500 flex items-center gap-2">
        <span class="w-2 h-2 rounded-full bg-primary-500"></span>
        当前仅管理 <strong class="text-slate-700">当前用户 (User)</strong> 环境变量
      </div>
      
      <div class="flex gap-2">
        <button 
          @click="fetchVars" 
          class="flex items-center gap-2 bg-slate-100 hover:bg-slate-200 text-slate-700 px-4 py-2 rounded-xl text-sm font-medium transition-colors"
        >
          <RefreshCw class="w-4 h-4" :class="loading ? 'animate-spin' : ''" />
          刷新
        </button>
        <button 
          @click="isAdding = true" 
          class="flex items-center gap-2 bg-primary-600 hover:bg-primary-700 text-white px-4 py-2 rounded-xl text-sm font-medium transition-colors"
        >
          <Plus class="w-4 h-4" />
          新建变量
        </button>
      </div>
    </div>

    <!-- 添加新变量表单 -->
    <div v-if="isAdding" class="bg-primary-50 border border-primary-200 p-4 rounded-xl flex gap-3 mb-6">
      <input 
        v-model="newKey" 
        placeholder="变量名 (如: JAVA_HOME)" 
        class="w-1/3 px-3 py-2 rounded-lg border border-primary-200 focus:border-primary-500 focus:ring-1 focus:ring-primary-500 outline-none text-sm"
      />
      <input 
        v-model="newValue" 
        placeholder="变量值 (如: C:\Program Files\Java)" 
        class="flex-1 px-3 py-2 rounded-lg border border-primary-200 focus:border-primary-500 focus:ring-1 focus:ring-primary-500 outline-none text-sm"
      />
      <button @click="handleAdd" class="bg-primary-600 text-white px-4 py-2 rounded-lg text-sm font-medium hover:bg-primary-700">保存</button>
      <button @click="isAdding = false" class="bg-white border border-slate-300 text-slate-600 px-4 py-2 rounded-lg text-sm font-medium hover:bg-slate-50">取消</button>
    </div>

    <!-- 列表 -->
    <div class="border border-slate-200 rounded-xl overflow-hidden bg-white shadow-sm">
      <div class="max-h-[450px] overflow-y-auto">
        <table class="w-full text-left text-sm text-slate-600">
          <thead class="bg-slate-50 text-slate-700 sticky top-0 border-b border-slate-200 shadow-sm z-10">
            <tr>
              <th class="px-4 py-3 font-semibold w-1/3">变量名 (Key)</th>
              <th class="px-4 py-3 font-semibold">变量值 (Value)</th>
              <th class="px-4 py-3 font-semibold w-24 text-center">操作</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-if="vars.length === 0 && !loading">
              <td colspan="3" class="px-4 py-8 text-center text-slate-400">暂无数据</td>
            </tr>
            <tr v-for="item in vars" :key="item.key" class="hover:bg-slate-50/50 group transition-colors">
              <td class="px-4 py-3 font-medium text-slate-700 truncate max-w-xs" :title="item.key">{{ item.key }}</td>
              <td class="px-4 py-3">
                <div v-if="editingKey === item.key" class="flex gap-2">
                  <input 
                    v-model="editValue" 
                    class="flex-1 px-2 py-1 border border-primary-300 focus:border-primary-500 rounded outline-none"
                    @keyup.enter="handleSave(item.key)"
                  />
                  <button @click="handleSave(item.key)" class="text-primary-600 hover:text-primary-700 p-1 bg-primary-50 rounded"><Save class="w-4 h-4"/></button>
                  <button @click="cancelEdit" class="text-slate-500 hover:text-slate-600 p-1 bg-slate-100 rounded"><X class="w-4 h-4"/></button>
                </div>
                <div v-else class="truncate max-w-md cursor-pointer hover:text-primary-600" :title="item.value" @dblclick="startEdit(item)">
                  {{ item.value }}
                </div>
              </td>
              <td class="px-4 py-3 text-center opacity-0 group-hover:opacity-100 transition-opacity">
                <button v-if="editingKey !== item.key" @click="startEdit(item)" class="text-blue-500 hover:bg-blue-50 p-1.5 rounded-lg mr-1 transition-colors" title="编辑">
                  <Edit2 class="w-4 h-4" />
                </button>
                <button v-if="editingKey !== item.key" @click="handleDelete(item.key)" class="text-red-500 hover:bg-red-50 p-1.5 rounded-lg transition-colors" title="删除">
                  <Trash2 class="w-4 h-4" />
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
