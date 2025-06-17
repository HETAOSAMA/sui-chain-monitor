# GitHub Actions 构建指南

## 🚀 概述

这个项目使用 GitHub Actions 自动构建后端应用，支持多平台构建（x86_64 和 ARM64）。

## 📋 工作流程

### 自动触发条件
- 推送到 `main` 或 `develop` 分支
- 创建 Pull Request 到 `main` 分支
- 推送版本标签（如 `v1.0.0`）

### 构建流程
1. **代码检查**: 运行 `cargo fmt`, `cargo clippy`, `cargo test`
2. **二进制构建**: 为 x86_64 和 ARM64 架构构建二进制文件
3. **Docker 构建**: 构建多平台 Docker 镜像并推送到 GitHub Container Registry
4. **Release 创建**: 当推送版本标签时，自动创建 GitHub Release

## 🛠️ 使用方法

### 1. 设置仓库

确保你的 GitHub 仓库已启用 GitHub Actions，并且有正确的权限设置。

### 2. 推送代码触发构建

```bash
# 推送到主分支触发构建
git push origin main

# 创建版本标签触发 Release
git tag v1.0.0
git push origin v1.0.0
```

### 3. 从 GitHub 下载构建产物

#### 方法一：使用脚本下载（推荐）

```bash
# 给脚本执行权限
chmod +x build-from-github.sh

# 列出可用版本
./build-from-github.sh list

# 下载最新版本的 ARM64 构建
./build-from-github.sh download latest arm64

# 完整流程：下载 + 打包 + 上传到服务器
./build-from-github.sh all v1.0.0 arm64
./build-from-github.sh upload 192.168.1.100 ubuntu arm64
```

#### 方法二：手动下载

1. 访问你的 GitHub 仓库的 Releases 页面
2. 选择需要的版本
3. 下载对应架构的 `.tar.gz` 文件

### 4. 使用 Docker 镜像

```bash
# 拉取镜像
docker pull ghcr.io/your-username/sui-chain-monitor/backend:latest

# 运行容器
docker run -p 8080:8080 ghcr.io/your-username/sui-chain-monitor/backend:latest
```

## 📦 构建产物

### 二进制文件
- `sui-chain-monitor-backend-linux-amd64.tar.gz` - x86_64 架构
- `sui-chain-monitor-backend-linux-arm64.tar.gz` - ARM64 架构

### Docker 镜像
- `ghcr.io/your-username/sui-chain-monitor/backend:latest`
- `ghcr.io/your-username/sui-chain-monitor/backend:v1.0.0`

## 🔧 配置

### 环境变量

在 GitHub 仓库的 Settings > Secrets and variables > Actions 中添加：

- `GITHUB_TOKEN` - 自动提供，用于推送 Docker 镜像到 GitHub Container Registry

### 自定义构建

修改 `.github/workflows/backend-build.yml` 文件来自定义构建流程：

```yaml
# 修改触发条件
on:
  push:
    branches: [ main, develop, feature/* ]

# 添加更多架构
strategy:
  matrix:
    include:
      - target: x86_64-unknown-linux-gnu
        os: ubuntu-latest
        name: linux-amd64
      - target: aarch64-unknown-linux-gnu
        os: ubuntu-latest
        name: linux-arm64
      # 添加更多目标...
```

## 🐛 故障排除

### 常见问题

1. **权限错误**
   - 确保仓库启用了 GitHub Actions
   - 检查 GITHUB_TOKEN 权限

2. **构建失败**
   - 查看 Actions 页面的构建日志
   - 确保 Rust 代码能通过 `cargo test`

3. **Docker 推送失败**
   - 确保 GitHub Container Registry 权限正确
   - 检查包名是否正确

### 查看构建状态

访问 `https://github.com/your-username/your-repo/actions` 查看构建状态和日志。

## 📚 相关文档

- [GitHub Actions 文档](https://docs.github.com/en/actions)
- [GitHub Container Registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry)
- [Rust 交叉编译](https://rust-lang.github.io/rustup/cross-compilation.html)

## 🎯 最佳实践

1. **版本管理**: 使用语义化版本号（如 v1.0.0）
2. **测试**: 确保所有测试通过后再合并到主分支
3. **安全**: 不要在代码中硬编码敏感信息
4. **文档**: 保持 README 和变更日志更新

## 📞 支持

如果遇到问题：
1. 查看 GitHub Actions 构建日志
2. 检查本文档的故障排除部分
3. 创建 GitHub Issue 描述问题
