# GitHub Contributor 仓库查询

输入一个 GitHub 用户名，查询该用户**作为 contributor 贡献过 commit 的所有仓库**，按年份聚合展示每个仓库的贡献次数。

## 架构

前后端彻底分离：

- **backend/** — Rust（axum）纯 API 服务
- **frontend/** — Vue 3 + Vite + TypeScript，手写轻样式，无 UI 组件库

数据来源为 GitHub GraphQL API 的 `contributionsCollection.commitContributionsByRepository`。由于该查询的 `from`/`to` 区间最大跨度为一年，后端按账号创建年份逐年切分、限并发 4 查询后聚合去重。

> 口径说明：与 GitHub 网页上的贡献图一致——只统计**默认分支上的 commit**，且要求提交邮箱已绑定该 GitHub 账号。PR 未被合并、或提交邮箱未关联账号的贡献不会出现。

## API

```
GET /api/contributions/{username}
```

响应：

```json
{
  "user": { "login": "...", "name": null, "avatarUrl": "...", "htmlUrl": "...", "createdAt": "..." },
  "repos": [
    {
      "nameWithOwner": "owner/repo",
      "url": "https://github.com/owner/repo",
      "stars": 123,
      "isFork": false,
      "language": "Rust",
      "description": "...",
      "years": [{ "year": 2023, "count": 12 }],
      "total": 12
    }
  ],
  "warnings": ["2024 年命中单年 100 仓库上限，该年数据可能被截断"]
}
```

错误：`404` 用户不存在；`503` token 未配置/无效；`502` GitHub 侧异常。错误体均为 `{ "error": "..." }`。

## 配置

### 后端 token（必需，两种提供方式）

调用 GitHub GraphQL API 必须带 token，只读、无任何 scope 的 Personal Access Token 即可。**推荐直接在页面顶部的 Token 输入框填写**（存放在浏览器 localStorage、仅发送给你自己部署的后端，后端优先使用它）；也可以在后端设置环境变量 `GITHUB_TOKEN`（页面留空时后端使用它）：

```powershell
$env:GITHUB_TOKEN = "ghp_xxxx"
```

#### 如何获取只读、无任何 scope 的 token

GitHub GraphQL API 强制要求认证，但查询公开数据不需要任何权限，用 **classic token 不勾选任何 scope** 即可（Fine-grained token 必须选择仓库范围，不适合本场景）：

1. 登录 GitHub，进入 **Settings → Developer settings → Personal access tokens → Tokens (classic)**（直达链接：`https://github.com/settings/tokens`）
2. 点击 **Generate new token → Generate new token (classic)**
3. 填写：
   - **Note**：随意填写，如 `github-contrib-repos 只读`
   - **Expiration**：按需选择有效期
   - **Select scopes**：**一个都不勾选**（不勾任何 scope 的 classic token 等价于只读访问公开数据，正好匹配本工具的需求）
4. 点击 **Generate token**，复制生成的 `ghp_` 开头字符串（**只显示这一次**，刷新或关闭页面后无法再看）
5. 使用方式二选一：
   - 临时（当前 PowerShell 会话）：`$env:GITHUB_TOKEN = "ghp_xxxx"`
   - 持久（写入用户环境变量）：

     ```powershell
     [Environment]::SetEnvironmentVariable("GITHUB_TOKEN", "ghp_xxxx", "User")
     ```

     持久方式设置后需重开终端窗口才对新进程生效。

后端与 GitHub 的通信支持标准 `HTTPS_PROXY` 环境变量代理。

### 前端运行时配置（构建后可改）

`frontend/public/config.js` 会被原样拷贝到 `dist/config.js`（不改名、不合并进 bundle），`index.html` 在 bundle 之前加载它。**后端地址变更时只需编辑 `dist/config.js` 一行，无需重新构建：**

```js
window.__APP_CONFIG__ = {
  apiBaseUrl: "http://localhost:8080", // 置空 "" 则回退同源 /api
};
```

## 构建与运行

```powershell
# 后端（监听端口默认 8080，可用 PORT 环境变量覆盖）
cd backend
$env:GITHUB_TOKEN = "ghp_xxxx"
cargo run --release

# 前端
cd frontend
npm install
npm run dev                 # 开发模式，/api 自动代理到 localhost:8080
npm run build              # 产物在 frontend/dist/，可部署到任意静态托管
```

## 部署（Zeabur + Vercel）

后端用 `backend/Dockerfile`（多阶段构建，运行镜像为 distroless，约 30MB，监听 `PORT` 环境变量指定的端口，默认 8000）：

1. [zeabur.com](https://zeabur.com) 用 GitHub 账号登录（免费档支持 Serverless 容器，无需绑卡）；
2. 创建项目 → 新建服务 → **Git** → 选择本仓库（若未自动识别 `backend/Dockerfile`，把服务根目录设为 `backend`）；
3. 服务 **Variables** 里添加 `GITHUB_TOKEN`（你的只读 token）；
4. 服务 **Networking** 生成公网域名（形如 `https://xxx.zeabur.app`，国内可直连）；
5. 前端部署到 Vercel 或任意静态托管，把 `frontend/public/config.js` 的 `apiBaseUrl` 改成后端地址后重新构建部署。

免费档为 Serverless 容器，长时间无流量会休眠，下次访问冷启动约几十秒。本地开发后端默认监听 8080。
