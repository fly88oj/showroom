#!/usr/bin/env bash
# 安装 showroom CLI 到 ~/.local/bin。
# 用法：install-cli.sh <下载到的 showroom 二进制> [platform_rsa.pub]
# 二进制与公钥由用户在 Showroom 控制台「帮助 → 工具下载」下载（平台无匿名分发面）。
set -euo pipefail

if [ $# -lt 1 ]; then
  echo "用法：$0 <showroom 二进制路径> [platform_rsa.pub]" >&2
  exit 2
fi
SRC=$1
PUB=${2:-}
[ -f "$SRC" ] || { echo "找不到文件：$SRC" >&2; exit 2; }

BIN_DIR=${HOME}/.local/bin
CONF_DIR=${HOME}/.showroom
mkdir -p "$BIN_DIR" "$CONF_DIR"
install -m 755 "$SRC" "$BIN_DIR/showroom"
[ -z "$PUB" ] || install -m 644 "$PUB" "$CONF_DIR/platform_rsa.pub"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "提示：把 $BIN_DIR 加入 PATH" ;;
esac
"$BIN_DIR/showroom" --version
echo "完成。下一步：showroom doctor"
