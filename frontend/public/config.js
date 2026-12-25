// 运行时配置：vite build 会把 public/ 下的此文件原样拷贝到 dist/config.js（不改名、不打进 bundle）。
// 部署后修改 apiBaseUrl 即可指向不同的后端地址，无需重新构建。
// 置空字符串时回退为同源 "/api"（配合 vite dev 代理或后端托管部署）。
window.__APP_CONFIG__ = {
  apiBaseUrl: "http://localhost:8080",
};
