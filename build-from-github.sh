#!/bin/bash

# 本地构建脚本 - 从 GitHub Actions 下载构建产物

set -e

# 颜色定义
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

REPO_OWNER="HETAOSAMA"  # 替换为你的 GitHub 用户名
REPO_NAME="sui-chain-monitor"  # 替换为你的仓库名

echo -e "${BLUE}📦 Sui Chain Monitor 构建下载工具${NC}"
echo "======================================"

# 检查依赖
check_dependencies() {
    echo -e "${YELLOW}🔍 检查依赖...${NC}"
    
    if ! command -v gh &> /dev/null; then
        echo -e "${RED}❌ GitHub CLI (gh) 未安装${NC}"
        echo "请安装 GitHub CLI: https://cli.github.com/"
        exit 1
    fi
    
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}❌ Docker 未安装${NC}"
        echo "请安装 Docker: https://docs.docker.com/get-docker/"
        exit 1
    fi
    
    echo -e "${GREEN}✅ 依赖检查通过${NC}"
}

# 列出可用的版本
list_releases() {
    echo -e "${YELLOW}📋 可用的发布版本:${NC}"
    gh release list --repo ${REPO_OWNER}/${REPO_NAME} --limit 10
}

# 下载指定版本的构建产物
download_release() {
    local VERSION=${1:-latest}
    local ARCH=${2:-arm64}
    
    echo -e "${YELLOW}📥 下载版本 ${VERSION} (${ARCH})...${NC}"
    
    # 创建下载目录
    mkdir -p downloads
    cd downloads
    
    # 下载二进制文件
    if [ "$VERSION" = "latest" ]; then
        gh release download --repo ${REPO_OWNER}/${REPO_NAME} --pattern "*linux-${ARCH}*"
    else
        gh release download ${VERSION} --repo ${REPO_OWNER}/${REPO_NAME} --pattern "*linux-${ARCH}*"
    fi
    
    # 解压文件
    for file in *.tar.gz; do
        if [ -f "$file" ]; then
            echo -e "${YELLOW}📂 解压 ${file}...${NC}"
            tar -xzf "$file"
        fi
    done
    
    cd ..
    echo -e "${GREEN}✅ 下载完成${NC}"
}

# 创建部署包
create_deployment_package() {
    local ARCH=${1:-arm64}
    
    echo -e "${YELLOW}📦 创建部署包...${NC}"
    
    # 创建部署目录
    mkdir -p deployment
    
    # 复制二进制文件
    if [ -f "downloads/sui-chain-monitor-backend" ]; then
        cp downloads/sui-chain-monitor-backend deployment/
        chmod +x deployment/sui-chain-monitor-backend
    else
        echo -e "${RED}❌ 未找到二进制文件${NC}"
        exit 1
    fi
    
    # 复制配置文件
    cp docker-compose.yml deployment/ 2>/dev/null || echo "docker-compose.yml 不存在"
    cp backend/.env.example deployment/.env.example 2>/dev/null || echo ".env.example 不存在"
    cp deploy.sh deployment/ 2>/dev/null || echo "deploy.sh 不存在"
    cp ARM_DEPLOYMENT.md deployment/ 2>/dev/null || echo "ARM_DEPLOYMENT.md 不存在"
    
    # 创建简单的安装脚本
    cat > deployment/install.sh << 'EOF'
#!/bin/bash

echo "🚀 Sui Monitor 安装脚本"

# 创建环境配置
if [ ! -f ".env" ]; then
    cp .env.example .env
    echo "⚠️  请编辑 .env 文件配置数据库密码等信息"
fi

# 设置权限
chmod +x sui-chain-monitor-backend
chmod +x deploy.sh 2>/dev/null || true

echo "✅ 安装完成！"
echo "📋 下一步："
echo "  1. 编辑 .env 文件"
echo "  2. 运行 ./sui-chain-monitor-backend 或使用 Docker"
EOF
    
    chmod +x deployment/install.sh
    
    # 打包
    tar -czf sui-monitor-deployment-${ARCH}.tar.gz -C deployment .
    
    echo -e "${GREEN}✅ 部署包创建完成: sui-monitor-deployment-${ARCH}.tar.gz${NC}"
}

# 上传到服务器
upload_to_server() {
    local SERVER_HOST=$1
    local SERVER_USER=${2:-root}
    local ARCH=${3:-arm64}
    
    if [ -z "$SERVER_HOST" ]; then
        echo -e "${RED}❌ 请提供服务器地址${NC}"
        echo "用法: $0 upload <server-host> [user] [arch]"
        exit 1
    fi
    
    local PACKAGE_NAME="sui-monitor-deployment-${ARCH}.tar.gz"
    
    if [ ! -f "$PACKAGE_NAME" ]; then
        echo -e "${RED}❌ 部署包 ${PACKAGE_NAME} 不存在${NC}"
        echo "请先运行: $0 package [arch]"
        exit 1
    fi
    
    echo -e "${YELLOW}🚀 上传到服务器 ${SERVER_USER}@${SERVER_HOST}...${NC}"
    
    # 上传文件
    scp ${PACKAGE_NAME} ${SERVER_USER}@${SERVER_HOST}:~/
    
    # 远程执行安装
    ssh ${SERVER_USER}@${SERVER_HOST} << EOF
        echo "📂 解压部署包..."
        tar -xzf ${PACKAGE_NAME}
        
        echo "🔧 开始安装..."
        ./install.sh
        
        echo "✅ 上传完成！"
        echo "📋 下一步："
        echo "  nano .env  # 编辑配置"
        echo "  ./sui-chain-monitor-backend  # 直接运行"
        echo "  或使用 Docker Compose"
EOF
    
    echo -e "${GREEN}✅ 上传到服务器完成${NC}"
}

# 显示帮助信息
show_help() {
    echo "用法: $0 <command> [options]"
    echo ""
    echo "命令:"
    echo "  list                                 - 列出可用版本"
    echo "  download [version] [arch]            - 下载构建产物"
    echo "  package [arch]                       - 创建部署包"
    echo "  upload <host> [user] [arch]          - 上传到服务器"
    echo "  all [version] [arch]                 - 完整流程"
    echo ""
    echo "参数:"
    echo "  version: 版本号 (默认: latest)"
    echo "  arch:    架构 (amd64/arm64, 默认: arm64)"
    echo "  host:    服务器地址"
    echo "  user:    SSH 用户名 (默认: root)"
    echo ""
    echo "示例:"
    echo "  $0 all v1.0.0 arm64                 # 完整流程"
    echo "  $0 download latest arm64             # 下载最新 ARM64 版本"
    echo "  $0 upload 192.168.1.100 ubuntu      # 上传到服务器"
    echo ""
    echo "注意: 需要先配置 GitHub CLI 认证"
    echo "  gh auth login"
}

# 完整流程
run_all() {
    local VERSION=${1:-latest}
    local ARCH=${2:-arm64}
    
    echo -e "${BLUE}🚀 开始完整流程 (版本: ${VERSION}, 架构: ${ARCH})${NC}"
    
    check_dependencies
    download_release ${VERSION} ${ARCH}
    create_deployment_package ${ARCH}
    
    echo -e "${GREEN}🎉 完成！${NC}"
    echo -e "${BLUE}📦 部署包: sui-monitor-deployment-${ARCH}.tar.gz${NC}"
    echo -e "${BLUE}📋 下一步: $0 upload <server-ip> [user] ${ARCH}${NC}"
}

# 主函数
case "${1:-help}" in
    "list")
        check_dependencies
        list_releases
        ;;
    "download")
        check_dependencies
        download_release ${2:-latest} ${3:-arm64}
        ;;
    "package")
        create_deployment_package ${2:-arm64}
        ;;
    "upload")
        upload_to_server $2 $3 ${4:-arm64}
        ;;
    "all")
        run_all ${2:-latest} ${3:-arm64}
        ;;
    "help"|*)
        show_help
        ;;
esac
