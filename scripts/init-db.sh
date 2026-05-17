#!/bin/bash
# BioRNA 数据库初始化脚本
# 用法: ./scripts/init-db.sh

set -e

echo "=========================================="
echo "BioRNA 数据库初始化"
echo "=========================================="

# 检查 Docker 是否运行
if ! docker info > /dev/null 2>&1; then
    echo "错误: Docker 未运行，请先启动 Docker"
    exit 1
fi

# 检查 grc_postgres 容器是否存在
if ! docker ps -q -f name=grc_postgres | grep -q .; then
    echo "错误: grc_postgres 容器未运行"
    echo "请先启动 PostgreSQL 容器"
    exit 1
fi

echo "✓ 检测到 grc_postgres 容器"

# 检查 biorna 数据库是否已存在
DB_EXISTS=$(docker exec grc_postgres psql -U postgres -tAc "SELECT 1 FROM pg_database WHERE datname='biorna'" 2>/dev/null || echo "")

if [ "$DB_EXISTS" = "1" ]; then
    echo "✓ biorna 数据库已存在"
    read -p "是否要重新初始化数据库？这将删除所有数据！(y/N): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        echo "正在删除现有数据库..."
        docker exec grc_postgres psql -U postgres -c "DROP DATABASE IF EXISTS biorna;"
        docker exec grc_postgres psql -U postgres -c "DROP USER IF EXISTS biorna_app;"
    else
        echo "跳过数据库创建"
        exit 0
    fi
fi

# 创建数据库用户（应用专用，非超级用户）
echo "正在创建数据库用户..."
docker exec grc_postgres psql -U postgres -c "
CREATE USER biorna_app WITH PASSWORD 'biorna_secure_password_change_me';
" 2>/dev/null || echo "用户可能已存在，继续..."

# 执行初始化 SQL
echo "正在创建数据库和表..."
docker exec -i grc_postgres psql -U postgres < scripts/init-biorna-db.sql

# 授权给应用用户
echo "正在配置权限..."
docker exec grc_postgres psql -U postgres -d biorna -c "
-- 授予 schema 使用权限
GRANT USAGE ON SCHEMA public TO biorna_app;

-- 授予表权限
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO biorna_app;

-- 授予序列权限（用于自增 ID）
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO biorna_app;

-- 设置默认权限（未来创建的表也自动授权）
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO biorna_app;

ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO biorna_app;
"

echo ""
echo "=========================================="
echo "✓ 数据库初始化完成！"
echo "=========================================="
echo ""
echo "数据库连接信息:"
echo "  Host: localhost"
echo "  Port: 5433"
echo "  Database: biorna"
echo "  Admin User: postgres"
echo "  App User: biorna_app"
echo "  App Password: biorna_secure_password_change_me"
echo ""
echo "默认管理员账户:"
echo "  Email: admin@biorna.io"
echo "  Password: admin123"
echo ""
echo "连接字符串:"
echo "  postgres://biorna_app:biorna_secure_password_change_me@localhost:5433/biorna"
echo ""
echo "请在生产环境中修改默认密码！"
echo "=========================================="
