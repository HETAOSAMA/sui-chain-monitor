# Vercel 部署指南

## 本地开发

1. 确保后端运行在 `http://localhost:8080`
2. 前端会自动使用 `.env.local` 中配置的 API 地址

## Vercel 部署步骤

### 1. 推送代码到 GitHub
```bash
git add .
git commit -m "Add environment variable support"
git push origin main
```

### 2. 在 Vercel 中配置环境变量

登录 [Vercel Dashboard](https://vercel.com/dashboard)，进入你的项目：

1. 进入项目设置 → Environment Variables
2. 添加以下环境变量：

```
Name: NEXT_PUBLIC_API_BASE_URL
Value: https://your-backend-api.com
Environment: Production, Preview, Development
```

### 3. 后端部署选项

你的后端需要部署到公网可访问的地址，推荐：

#### 选项 A: Railway
1. 注册 [Railway](https://railway.app/)
2. 连接 GitHub 仓库
3. 选择后端目录进行部署
4. 获得类似 `https://your-app.railway.app` 的地址

#### 选项 B: Fly.io
1. 注册 [Fly.io](https://fly.io/)
2. 使用 flyctl 部署 Rust 应用
3. 获得类似 `https://your-app.fly.dev` 的地址

#### 选项 C: Digital Ocean App Platform
1. 注册 Digital Ocean
2. 使用 App Platform 部署
3. 获得公网访问地址

### 4. 更新 Vercel 环境变量

将步骤3中获得的后端地址设置到 Vercel 的环境变量中：

```
NEXT_PUBLIC_API_BASE_URL=https://your-actual-backend-domain.com
```

### 5. 重新部署

修改环境变量后，Vercel 会自动重新部署。或者你可以手动触发部署。

## 环境变量说明

- `NEXT_PUBLIC_API_BASE_URL`: 后端 API 的基础地址
  - 本地开发: `http://localhost:8080`
  - 生产环境: `https://your-backend-domain.com`

## 注意事项

1. ⚠️ 环境变量必须以 `NEXT_PUBLIC_` 开头才能在客户端使用
2. 🔒 确保后端 CORS 配置允许你的 Vercel 域名
3. 🌐 后端地址必须是 HTTPS（生产环境）
4. 🔄 修改环境变量后需要重新部署

## 测试

部署完成后，检查：
1. 前端页面是否正常加载
2. API 请求是否成功
3. 数据是否正确显示

如果遇到问题，检查：
1. Vercel 的 Environment Variables 设置
2. 后端 CORS 配置
3. 浏览器网络面板的错误信息
