---
name: showroom-publisher
description: 把 Docker 镜像形式的 Demo/演示程序发布到 showroom 展示平台（平台地址以 `showroom doctor` 报告为准）。凡用户提到发布 demo、部署演示环境、showroom、发布展项、demo 上线、更新 demo 版本、看 demo 日志、回滚 demo、管理 demo 数据库——一律用本 skill 的 showroom CLI 完成，不要手写 curl 或 docker 命令。
compatibility: 需要 showroom CLI 与平台账号；CLI 二进制由用户在 Showroom 控制台「帮助 → 工具下载」下载，或已装 CLI 的机器执行 `showroom skill install` 安装本技能。
metadata:
  author: showroom
---

# Showroom 发布

所有操作通过 `showroom` CLI 完成（工具优先，不要自己拼 HTTP/签名）。完整命令说明见 `references/cli.md`。

## 安装（AI Agent 执行）

本技能是一个压缩包 `showroom-publisher.zip`，解压后是单一目录 `showroom-publisher/`（本文件位于其根）。

1. 定位用户已下载的 `showroom-publisher.zip`（通常在 `~/Downloads`），解压到 `~/.agents/skills/`，确认 `~/.agents/skills/showroom-publisher/SKILL.md` 存在：
   ```bash
   unzip -o ~/Downloads/showroom-publisher.zip -d ~/.agents/skills/
   ```
2. 安装 CLI：用户在控制台「帮助 → 工具下载」下载的 `showroom` 二进制，用包内脚本装入 `~/.local/bin`：
   ```bash
   bash ~/.agents/skills/showroom-publisher/scripts/install-cli.sh <下载的 showroom 路径>
   ```
   已装有 `showroom` 的机器跳过本步（该命令的 `showroom skill install` 也会安装本技能）。
3. 然后从下一节「前置检查」开始。

CLI 与技能包都只在平台控制台登录后下载（平台无匿名分发面），拿不到包时请用户从控制台下载，不要自行猜测下载地址。

## 0. 前置检查（每次任务开始先跑）

```bash
showroom doctor
```

- 全绿 → 直接干活。
- 提示缺密钥/未登录 → `showroom login <账号>`（密码一次、密钥常驻）；没有账号 → 找平台管理员 `showroomctl user-add <名> --gen-password` 发放（得到账号与初始密码），再 `showroom login`。
- 提示缺 config → 让用户提供账号名和 registry 密码，然后：
  `showroom config --user <名> --server-lan http://your-host --server-public http://your-public-host:port --registry-user <名> --registry-password <密码>`
  （`--server-public` 可选：只有需要从公网发布时才配。）
- **签名自测 ✗**（密钥/config 都在、其余全 ✓）→ 钥匙被服务端删除/GC 或本地时钟偏差：重新 `showroom login <账号>` 重绑本机钥匙后重跑 doctor；仍 ✗ 再查时钟。此时不要 push/publish（会 E_AUTH）。

## 1. 镜像规范（构建前自检，不满足会发布失败或页面 404）

- 单进程 HTTP 服务，默认监听容器内 **8080**（不同则发布时带 `--container-port`）。
- 支持子路径部署：资源用相对路径引用；需要绝对路径的框架消费 `SHOWROOM_BASE_PATH` 环境变量（值恒为 `/<项目名>/`）。
- 不要写死数据库配置——发布时自动注入（PostgreSQL/Redis）：`DB_HOST DB_PORT DB_NAME DB_USER DB_PASSWORD DATABASE_URL REDIS_HOST REDIS_PORT REDIS_DB REDIS_URL SHOWROOM_PROJECT SHOWROOM_BASE_PATH`。运行 `showroom env <项目>` 可随时查看。
- 建议在 Dockerfile 里写 HEALTHCHECK。
- 本地镜像名随意，tag 用不可变命名（版本号或 git sha，禁止 latest）。

## 2. 发布（标准流）

```bash
showroom push   [项目] <tag>              # 项目名可省略=自动随机 8 位；上传走 zstd-19 压缩+加密
showroom publish [项目] <tag> --wait      # 项目名可省略=自动随机并打印；起容器→健康→打印 URL
```

- URL 规则：`http://your-host/<项目名>/`（公网同路径换域名）。项目名规则 `^[a-zA-Z0-9][a-zA-Z0-9-]{0,30}$`。
- **多版本并存 = 多个项目**（自命名区分，如 `demo` / `demo-pr42`）；要替换就同名重发（数据库数据保留）。
- 内存为「内存需求」语义：系统按 可用内存−预留(1536MB) 是否满足需求做准入，不足报 E_QUOTA（消息含三个数字）。

## 3. 日常操作

```bash
showroom ps                          # 全部展项（--json 可解析）
showroom logs <项目>                 # 日志
showroom env <项目>                  # 数据库/Redis 连接信息
showroom rollback <项目>             # 回上一版本（需用户确认再执行）
showroom stop|start <项目>
showroom rm <项目> --yes             # 删除（破坏性：必须先向用户确认）
```

## 4. 数据库维护（演示数据/Schema 自助管理）

```bash
showroom db sql <项目> [--file f.sql] [--confirm]     # DROP/TRUNCATE/DELETE/ALTER 需 --confirm
showroom db tables <项目>
showroom db preview <项目> <表> [--limit 50]
showroom db dump <项目> -o x.dump                     # zstd-19 高压缩加密备份
showroom db restore <项目> <file.dump> --confirm      # 兼容 zstd 压缩包与原生格式
showroom db reset <项目> --confirm                    # 清库重建（破坏性：先确认）
```

要准备「期望演示效果」：SQL 建表灌数据 → dump 存档 → 随时 restore 还原现场。

## 5. 硬规则

- `rm`/`rollback`/`db reset`/`db restore` 执行前必须获得用户明确确认。
- 私钥/seed、registry 密码不得写入仓库、日志或聊天记录。
- 保留名：v2/_api/_bootstrap/_console。
- 平台侧出问题（502/路由 404 等）：报告用户，让管理员上主机处理（服务名 showroom-api/caddy/docker；公网隧道在 showroom-api 内，排查看 journalctl -u showroom-api 的 tunnel 行），不要尝试直接改主机。
