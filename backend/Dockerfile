# 多阶段构建 Dockerfile，支持跨平台构建
FROM --platform=$BUILDPLATFORM rust:1.75-slim as builder

# 声明构建参数
ARG TARGETPLATFORM
ARG BUILDPLATFORM

# 安装必要的系统依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# 如果是跨平台构建，安装交叉编译工具
RUN if [ "$TARGETPLATFORM" = "linux/arm64" ] && [ "$BUILDPLATFORM" != "linux/arm64" ]; then \
        apt-get update && \
        apt-get install -y gcc-aarch64-linux-gnu && \
        rustup target add aarch64-unknown-linux-gnu && \
        rm -rf /var/lib/apt/lists/*; \
    fi

# 设置工作目录
WORKDIR /app

# 复制 Cargo 文件
COPY backend/Cargo.toml backend/Cargo.lock ./

# 创建假的 main.rs 来构建依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs

# 设置交叉编译环境变量（如果需要）
RUN if [ "$TARGETPLATFORM" = "linux/arm64" ] && [ "$BUILDPLATFORM" != "linux/arm64" ]; then \
        export CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc && \
        export CXX_aarch64_unknown_linux_gnu=aarch64-linux-gnu-g++ && \
        export AR_aarch64_unknown_linux_gnu=aarch64-linux-gnu-ar && \
        export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc && \
        cargo build --target aarch64-unknown-linux-gnu --release; \
    else \
        cargo build --release; \
    fi && rm -rf src

# 复制源代码
COPY backend/src ./src
COPY backend/migrations ./migrations

# 构建应用
RUN if [ "$TARGETPLATFORM" = "linux/arm64" ] && [ "$BUILDPLATFORM" != "linux/arm64" ]; then \
        export CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc && \
        export CXX_aarch64_unknown_linux_gnu=aarch64-linux-gnu-g++ && \
        export AR_aarch64_unknown_linux_gnu=aarch64-linux-gnu-ar && \
        export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc && \
        cargo build --target aarch64-unknown-linux-gnu --release; \
    else \
        cargo build --release; \
    fi

# 运行时阶段
FROM --platform=$TARGETPLATFORM debian:bookworm-slim

# 声明构建参数
ARG TARGETPLATFORM
ARG BUILDPLATFORM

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
RUN if [ "$TARGETPLATFORM" = "linux/arm64" ] && [ "$BUILDPLATFORM" != "linux/arm64" ]; then \
        echo "Copying cross-compiled ARM64 binary"; \
    else \
        echo "Copying native binary"; \
    fi

COPY --from=builder /app/target/*/release/sui-chain-monitor-backend /app/sui-chain-monitor-backend

# 复制配置文件
COPY backend/migrations ./migrations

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
