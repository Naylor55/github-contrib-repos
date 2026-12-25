<script setup lang="ts">
import { computed, ref } from 'vue'
import { fetchContributions } from './api'
import type { ApiResponse } from './types'
import RepoTable from './components/RepoTable.vue'

const TOKEN_KEY = 'github_token'
const THEME_KEY = 'theme'

// 主题：优先 localStorage 记忆，其次跟随系统偏好
const theme = ref(
  localStorage.getItem(THEME_KEY) ??
    (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'),
)

function applyTheme() {
  document.documentElement.dataset.theme = theme.value
}

function toggleTheme() {
  theme.value = theme.value === 'dark' ? 'light' : 'dark'
  localStorage.setItem(THEME_KEY, theme.value)
  applyTheme()
}

applyTheme()

const username = ref('')
const token = ref(localStorage.getItem(TOKEN_KEY) ?? '')
const loading = ref(false)
const error = ref('')
const result = ref<ApiResponse | null>(null)
// 是否展示用户自己创建（拥有）的仓库
const includeOwn = ref(true)

/** 过滤后的仓库列表：不勾选时排除 owner 为该用户本人的仓库 */
const filteredRepos = computed(() => {
  if (!result.value) return []
  if (includeOwn.value) return result.value.repos
  const owner = result.value.user.login.toLowerCase()
  return result.value.repos.filter(
    (r) => r.nameWithOwner.split('/')[0].toLowerCase() !== owner,
  )
})

function saveToken() {
  localStorage.setItem(TOKEN_KEY, token.value.trim())
}

async function search() {
  const name = username.value.trim()
  if (!name || loading.value) return
  loading.value = true
  error.value = ''
  result.value = null
  try {
    result.value = await fetchContributions(name, token.value)
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e)
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="page">
    <header class="hero">
      <div>
        <h1>GitHub Contributor 仓库查询</h1>
        <p>输入 GitHub 用户名，列出其作为 contributor 贡献过 commit 的所有仓库</p>
      </div>
      <button class="theme-toggle" type="button" title="切换主题" @click="toggleTheme">
        <!-- 浅色时显示月亮（点击切到深色），深色时显示太阳 -->
        <svg
          v-if="theme === 'dark'"
          class="icon-sun"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <circle cx="12" cy="12" r="5" />
          <line x1="12" y1="1" x2="12" y2="3" />
          <line x1="12" y1="21" x2="12" y2="23" />
          <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
          <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
          <line x1="1" y1="12" x2="3" y2="12" />
          <line x1="21" y1="12" x2="23" y2="12" />
          <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
          <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
        </svg>
        <svg
          v-else
          class="icon-moon"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
        </svg>
      </button>
    </header>

    <form class="search" @submit.prevent="search">
      <input
        v-model="username"
        type="text"
        placeholder="GitHub 用户名，如 Naylor55"
        :disabled="loading"
        spellcheck="false"
      />
      <button type="submit" :disabled="loading || !username.trim()">
        {{ loading ? '查询中…' : '查询' }}
      </button>
    </form>

    <div class="token-row">
      <input
        v-model="token"
        @change="saveToken"
        type="password"
        placeholder="GitHub Token（可选，留空则使用后端环境变量配置的 token）"
        spellcheck="false"
        autocomplete="off"
      />
      <span class="token-hint">
        只读 token 即可，本地浏览器记忆，仅发送给你自己部署的后端 ·
        <a
          href="https://github.com/Naylor55/github-contrib-repos#%E5%A6%82%E4%BD%95%E8%8E%B7%E5%8F%96%E5%8F%AA%E8%AF%BB%E6%97%A0%E4%BB%BB%E4%BD%95-scope-%E7%9A%84-token"
          target="_blank"
          rel="noopener"
        >如何获取只读 token？</a>
      </span>
    </div>

    <p v-if="loading" class="status">正在逐年聚合贡献数据，账号越久需要切分的年份区间越多，请稍候…</p>
    <p v-if="error" class="error">{{ error }}</p>

    <template v-if="result">
      <div v-for="w in result.warnings" :key="w" class="warning">⚠ {{ w }}</div>

      <div class="user-card">
        <img :src="result.user.avatarUrl" :alt="result.user.login" class="avatar" />
        <div class="user-meta">
          <a :href="result.user.htmlUrl" target="_blank" rel="noopener" class="user-login">
            {{ result.user.login }}
          </a>
          <span v-if="result.user.name" class="user-name">{{ result.user.name }}</span>
          <span class="user-since">注册于 {{ result.user.createdAt.slice(0, 10) }}</span>
        </div>
        <div class="user-stats">
          <div><b>{{ filteredRepos.length }}</b><span>仓库</span></div>
          <div>
            <b>{{ filteredRepos.reduce((s, r) => s + r.total, 0) }}</b><span>贡献</span>
          </div>
        </div>
      </div>

      <label class="own-toggle">
        <input v-model="includeOwn" type="checkbox" />
        展示自己创建的仓库
      </label>

      <RepoTable v-if="filteredRepos.length" :repos="filteredRepos" />
      <p v-else-if="result.repos.length" class="status">已过滤掉全部自己创建的仓库。</p>
      <p v-else class="status">该用户在默认分支上没有任何被计入的 commit 贡献（注意：PR 未被合并、或提交邮箱未绑定账号的贡献不会出现）。</p>
    </template>
  </div>
</template>

<style scoped>
.page {
  max-width: 960px;
  margin: 0 auto;
  padding: 32px 16px 64px;
}

.hero {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}

.hero h1 {
  font-size: 22px;
  margin: 0 0 4px;
}

.hero p {
  margin: 0 0 8px;
  color: var(--text-muted);
}

.theme-toggle {
  padding: 6px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--panel);
  color: var(--text-muted);
  cursor: pointer;
  display: inline-flex;
  align-items: center;
}

.theme-toggle svg {
  width: 16px;
  height: 16px;
}

.theme-toggle:hover {
  color: var(--text);
  border-color: var(--accent);
}

.search {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

.search input {
  flex: 1;
  padding: 9px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  font-size: 14px;
  outline: none;
}

.search input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--focus-ring);
}

.search button {
  padding: 9px 20px;
  border: none;
  border-radius: var(--radius);
  background: var(--accent);
  color: #fff;
  font-size: 14px;
  cursor: pointer;
}

.search button:hover:not(:disabled) {
  background: var(--accent-hover);
}

.search button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.token-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 16px;
}

.token-row input {
  flex: 1;
  max-width: 420px;
  padding: 7px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  font-size: 13px;
  outline: none;
}

.token-row input:focus {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--focus-ring);
}

.token-hint {
  font-size: 12px;
  color: var(--text-muted);
}

.status {
  color: var(--text-muted);
}

.error {
  padding: 10px 12px;
  border: 1px solid var(--danger);
  border-radius: var(--radius);
  background: var(--panel);
  color: var(--danger);
}

.warning {
  padding: 10px 12px;
  margin-bottom: 8px;
  border: 1px solid var(--warn-border);
  border-radius: var(--radius);
  background: var(--warn-bg);
}

.user-card {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 14px 16px;
  margin: 12px 0 20px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  flex-wrap: wrap;
}

.avatar {
  width: 56px;
  height: 56px;
  border-radius: 50%;
}

.user-meta {
  display: flex;
  flex-direction: column;
}

.user-login {
  font-weight: 600;
  font-size: 16px;
}

.user-name {
  color: var(--text-muted);
}

.user-since {
  font-size: 12px;
  color: var(--text-muted);
}

.user-stats {
  display: flex;
  gap: 24px;
  margin-left: auto;
}

.user-stats div {
  text-align: center;
}

.user-stats b {
  display: block;
  font-size: 18px;
}

.user-stats span {
  font-size: 12px;
  color: var(--text-muted);
}

.own-toggle {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin-bottom: 12px;
  cursor: pointer;
  color: var(--text-muted);
  user-select: none;
}

.own-toggle input {
  accent-color: var(--accent);
  cursor: pointer;
}
</style>
