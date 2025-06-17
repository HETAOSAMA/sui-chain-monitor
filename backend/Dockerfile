# 多阶段构建 Dockerfile，支持跨平台构建
FROM --platform=$BUILDPLATFORM rust:1.85-slim AS builder

# 安装必要的系统依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

# 设置环境变量强制使用 vendored OpenSSL
ENV OPENSSL_STATIC=1

# 设置工作目录
WORKDIR /app

# 复制 Cargo 文件
COPY backend/Cargo.toml backend/Cargo.lock ./

# 创建假的 main.rs 来构建依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs

# 构建依赖（缓存层）
RUN cargo build --release && rm -rf src

# 复制源代码
COPY backend/src ./src

# 构建应用
RUN cargo build --release

# 运行时阶段
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# 创建应用用户
RUN useradd -r -s /bin/false sui-monitor

# 设置工作目录
WORKDIR /app

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/sui-chain-monitor-backend /app/sui-chain-monitor-backend

# 设置权限
RUN chown -R sui-monitor:sui-monitor /app
USER sui-monitor

# 暴露端口
EXPOSE 8080

# 健康检查
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# 启动应用
CMD ["./sui-chain-monitor-backend"]
