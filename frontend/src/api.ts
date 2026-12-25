import type { ApiResponse } from './types'

/** 运行时可改的后端地址：来自 dist/config.js，未配置时回退同源 /api（dev 走 vite 代理） */
function apiBase(): string {
  const configured = window.__APP_CONFIG__?.apiBaseUrl?.replace(/\/+$/, '') ?? ''
  return configured ? `${configured}/api` : '/api'
}

export async function fetchContributions(username: string, token?: string): Promise<ApiResponse> {
  const headers: Record<string, string> = {}
  if (token && token.trim()) {
    headers['X-GitHub-Token'] = token.trim()
  }
  const res = await fetch(`${apiBase()}/contributions/${encodeURIComponent(username)}`, {
    headers,
  })
  if (!res.ok) {
    const body = (await res.json().catch(() => null)) as { error?: string } | null
    throw new Error(body?.error ?? `请求失败 (HTTP ${res.status})`)
  }
  return (await res.json()) as ApiResponse
}
