export interface YearCount {
  year: number
  count: number
}

export interface RepoAgg {
  nameWithOwner: string
  url: string
  stars: number
  isFork: boolean
  language: string | null
  description: string | null
  years: YearCount[]
  total: number
}

export interface UserInfo {
  login: string
  name: string | null
  avatarUrl: string
  htmlUrl: string
  createdAt: string
}

export interface ApiResponse {
  user: UserInfo
  repos: RepoAgg[]
  warnings: string[]
}
