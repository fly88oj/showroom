// —— help.ts：帮助页静态内容（CLI 对照/错误码/工具下载/注入环境变量清单）——
// 迁移自原版 dist/js 内嵌帮助文案；非 mock 数据。
export const CLI_TABLE: { web: string; cli: string; adminOnly?: boolean }[] = [
  { web: "账号密码登录（自动绑定本机）", cli: "showroom login <账号>" },
  { web: "退出登录", cli: "showroom logout" },
  { web: "修改密码（登录态自助）", cli: "控制台菜单「修改密码…」入口（CLI 暂无）" },
  { web: "生成/重置本机签名密钥（调试用）", cli: "showroom keygen" },
  { web: "发放新账号（初始密码 / 管理员）", cli: "showroomctl user-add <账号> --gen-password [--admin]", adminOnly: true },
  { web: "重置密码（管理员，账号表行内）", cli: "showroomctl user-passwd <账号> --gen-password", adminOnly: true },
  { web: "项目列表", cli: "showroom ps" },
  { web: "发布（上传镜像 / 镜像库）/ 上传入库", cli: "showroom publish / push" },
  { web: "启动 / 停止 / 回滚 / 删除", cli: "showroom start / stop / rollback / rm" },
  { web: "日志 / 环境变量", cli: "showroom logs / showroom env" },
  { web: "SQL 执行 / 表清单 / 预览", cli: "showroom db sql / tables / preview" },
  { web: "备份下载 / 恢复上传 / 重置", cli: "showroom db dump / restore / reset" },
];

/** Skill 包解压安装后由 AI 助手执行：粘贴给助手即可（包在控制台登录后下载，助手拿不到下载地址）。 */
export const SKILL_AGENT_MSG = `安装 Showroom 发布技能：
1. 找到我已从 Showroom 控制台下载的 showroom-publisher.zip（一般在 ~/Downloads），解压到 ~/.agents/skills/，确认 ~/.agents/skills/showroom-publisher/SKILL.md 存在。
2. 按 SKILL.md 执行：用 scripts/install-cli.sh 安装我下载的 showroom 二进制，然后 showroom doctor。
完成后告诉我结果。`;

export type ToolEntry = { file: string; desc: string; agent?: string };
export const TOOLS_TABLE: ToolEntry[] = [
  { file: "showroom", desc: "CLI 二进制（Linux x86_64）：下载后 chmod +x showroom 放入 PATH（如 ~/.local/bin）。" },
  { file: "showroom-publisher.zip", desc: "Agent Skill 包：AI 助手的 Showroom 发布技能（SKILL.md、CLI 参考、安装脚本）。解压到 ~/.agents/skills/ 即安装。", agent: SKILL_AGENT_MSG },
  { file: "platform_rsa.pub", desc: "平台公钥（PEM）：镜像上传与数据库恢复的加密信封公钥。" },
];

export const ERROR_TABLE: { code: string; desc: string }[] = [
  { code: "E_CONFIRM", desc: "危险 SQL（DROP/TRUNCATE/DELETE/ALTER）需二次确认：控制台弹出确认框后自动续发；CLI 加 --confirm 重发。" },
  { code: "E_AUTH", desc: "登录凭据校验未通过（常见于本设备登录状态过期或被收回、更换设备）。重新用账号密码登录即可自动修复（CLI 同：showroom login 重登）；仍失败可用 showroom doctor 排查时钟偏差。" },
  { code: "E_NAME", desc: "命名不符合规则 ^[a-zA-Z0-9][a-zA-Z0-9-]{0,30}$ 或使用了保留名（v2/_api/_bootstrap/_console）。" },
  { code: "E_QUOTA", desc: "超出限额：内存配额 / 导入体积 / 磁盘空间（扣除预留）不足；请调低内存配置、精简镜像，磁盘不足时可在「镜像库」删除旧镜像后重试。" },
  { code: "E_NOTFOUND", desc: "项目或上传/下载会话不存在。" },
  { code: "E_STATE", desc: "当前状态不允许该操作（如容器状态冲突、恢复/重置缺确认标记）。" },
  { code: "E_NET", desc: "网络或服务不可用，稍后重试。" },
  { code: "502", desc: "项目服务异常（容器未就绪或已崩溃），请联系管理员。" },
];
