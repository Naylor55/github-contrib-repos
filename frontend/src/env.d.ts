/// <reference types="vite/client" />

declare global {
  interface Window {
    /** 由 index.html 先于 bundle 引入的 dist/config.js 注入 */
    __APP_CONFIG__?: {
      apiBaseUrl: string
    }
  }
}

export {}
