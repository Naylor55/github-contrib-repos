import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig({
  plugins: [vue()],
  server: {
    // 开发模式下把 /api 代理到本地后端，前端代码无需关心地址
    proxy: {
      '/api': 'http://localhost:8080',
    },
  },
})
