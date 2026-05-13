# DeepSeek TUI ZH — v0.8.18-32 Special Edition

[![Version](https://img.shields.io/badge/version-0.8.18--32-blue)](https://github.com/czf0718/DeepSeek-TUI-ZH)
[![Rust](https://img.shields.io/badge/rust-1.88+-orange)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

DeepSeek TUI 中文特别版。基于 v0.8.18 中文化版本，完整合并 v0.8.32 所有安全修复、Bug 修复和功能增强。

## 🚀 快速开始

```bash
# 安装
cargo install --git https://github.com/czf0718/DeepSeek-TUI-ZH --branch zh-v0.8.19

# 运行
deepseek-tui

# 查看版本
deepseek-tui --version
# → deepseek 0.8.18

# 系统诊断
deepseek-tui doctor
deepseek-tui doctor --json
```

## 🔄 v0.8.18 → v0.8.32 迁移对比

| 类别 | v0.8.18 | v0.8.18-32 | 新增 |
|------|---------|------------|------|
| 安全修复 | 基础 | ✅ 完整 | 4 项 |
| Bug 修复 | 基础 | ✅ 完整 | 8 项 |
| 功能工具 | 基础 | ✅ 完整 | 5 个新工具 |
| 斜杠命令 | 基础 | ✅ 完整 | 3 个新命令 |
| 搜索引擎 | 仅 DDG/Bing | ✅ 扩展 | Tavily + Bocha |
| API 提供商 | 基础 | ✅ 扩展 | AtlasCloud |
| UX 改进 | 基础 | ✅ 增强 | 4 项 |
| 诊断能力 | 基础 | ✅ 增强 | 依赖探测 + 终端检测 |
| 构建状态 | — | ✅ | cargo check 通过 |

### 🔒 安全修复（P0）

| 特性 | 说明 |
|------|------|
| **子进程环境净化** | API Key 不再泄漏到 exec_shell / MCP / hooks / LSP / repl 子进程 |
| **fetch_url SSRF 加固** | 手动重定向链 + 逐跳 SSRF 校验 + IPv6 括号标准化 |
| **路径遍历防护** | `resolve_path()` 拒绝 `..` 和空路径，覆盖 12+ 文件工具 |
| **符号链接限制** | 4 个 WalkBuilder 改为 `follow_links(false)` |

### 🐛 Bug 修复（P1）

| 特性 | 说明 |
|------|------|
| **Markdown 下划线标识符** | `deepseek_tui` 不再被渲染为斜体 |
| **@-mention UTF-8 截断** | CJK/emoji 内容截断不再产生 U+FFFD |
| **read_file PDF 纯 Rust** | `pdf-extract` 替代 `pdftotext`，零系统依赖 |
| **read_file chunked 读取** | `start_line`/`max_lines` 参数，200 行窗口 + XML 包装 |
| **vLLM reasoning_effort** | `chat_template_kwargs.enable_thinking` 替代 Anthropic 字段 |
| **审批模态可折叠** | Tab 键切换全屏/单行横幅 |
| **Shell 任务 O(1) 刷新** | `tail_from_buffer()` 替代全量克隆 |
| **中文推理语言** | 语言指令覆盖 `reasoning_content` + 最终回复 |

### ✨ 功能增强（P2）

#### 新工具

| 工具 | 功能 | 依赖 |
|------|------|------|
| `js_execution` | Node.js 代码执行，120s 超时 | Node.js (可选) |
| `pandoc_convert` | 11 种文档格式互转 | pandoc (可选) |
| `image_ocr` | tesseract 图片文字提取 | tesseract (可选) |
| `image_analyze` | Vision 模型图像理解 | VISION_MODEL_ENABLED=1 + API Key |
| `notify` | 桌面通知（OSC 9 / BEL / notify-send） | 无 |

#### 新命令

| 命令 | 功能 |
|------|------|
| `/change` | 显示最新 changelog（支持翻译） |
| `/feedback` | 提交 bug/feature/security 反馈 |
| `/status` | 运行时诊断：session/model/token/sub-agent |

#### 其他

| 特性 | 说明 |
|------|------|
| **deepseek doctor** | 工具依赖诊断（Python/Node/tesseract/pandoc/pdftotext）+ Terminal Quirks |
| **web_search 后端** | `DEEPSEEK_SEARCH_PROVIDER=tavily\|bocha` + API Key |
| **AtlasCloud provider** | `DEEPSEEK_PROVIDER=atlascloud` 一等公民支持 |
| **MCP HTTP Headers** | 自定义 Headers + 过滤/效验（防注入） |
| **快照 2GB 上限** | `DEEPSEEK_SNAPSHOT_MAX_GB` 防止大目录首次 git add 卡死 |

### 🎨 UX 改进（P3）

| 特性 | 说明 |
|------|------|
| **会话选择器高亮** | 选中行 BOLD 字体 + 深色终端高对比 |
| **启动空状态** | 显示版本号、模型名称、当前工作目录 |
| **low_motion 自动检测** | SSH/Termius/Ptyxis/VS Code/Ghostty 自动降帧 |
| **v4-best-practices 技能** | 3 条 V4 工作流规则 |
| **Toast 叠加修复** | Composer-Footer 间隙夹紧，toast 不再遮挡输入 |
| **翻译 heuristic** | CJK vs Latin 字符加权检测，支持中/日/韩 |

## 🔧 配置

### 新搜索后端

```bash
# Tavily
export DEEPSEEK_SEARCH_PROVIDER=tavily
export DEEPSEEK_SEARCH_API_KEY=your-tavily-key

# Bocha（中国大陆友好）
export DEEPSEEK_SEARCH_PROVIDER=bocha
export DEEPSEEK_SEARCH_API_KEY=your-bocha-key
```

### AtlasCloud Provider

```toml
# ~/.deepseek/config.toml
provider = "atlascloud"

[providers.atlascloud]
api_key = "your-atlascloud-key"
# model = "deepseek-ai/deepseek-v4-pro"
```

### Vision Model

```bash
export VISION_MODEL_ENABLED=1
export VISION_MODEL_API_KEY=your-openai-key
export VISION_MODEL=gpt-4o
```

### 快照大小限制

```bash
# 默认 2GB，设为 0 禁用限制
export DEEPSEEK_SNAPSHOT_MAX_GB=0
```

## 📊 新增文件清单

| 文件 | 用途 |
|------|------|
| `src/child_env.rs` | 子进程环境净化（445 行 + 测试） |
| `src/dependencies.rs` | 工具依赖探测（247 行） |
| `src/tools/js_execution.rs` | Node.js 代码执行工具 |
| `src/tools/pandoc_convert.rs` | 文档格式转换工具 |
| `src/tools/image_ocr.rs` | tesseract OCR 工具 |
| `src/tools/image_analyze.rs` | Vision 模型图像分析 |
| `src/tools/notify.rs` | 桌面通知工具 |
| `src/commands/change.rs` | /change 命令 |
| `src/commands/feedback.rs` | /feedback 命令 |
| `src/commands/status.rs` | /status 命令 |
| `src/tui/translation.rs` | 翻译 heuristic 检测 |
| `src/tui/assets/skills/v4-best-practices/SKILL.md` | V4 工作流技能包 |

## 🏗️ 构建

```bash
# 开发构建
cargo build

# 发布构建
cargo build --release

# 运行测试
cargo test

# 运行特定模块测试
cargo test child_env:: dependencies::
```

## 📋 要求

- Rust 1.88+
- 可选：Python 3（code_execution）、Node.js（js_execution）、pandoc（pandoc_convert）、tesseract（image_ocr）

## 📄 许可证

MIT License — 详见 [LICENSE](LICENSE)

## 🙏 致谢

- [DeepSeek-TUI](https://github.com/Hmbown/DeepSeek-TUI) — 上游项目 v0.8.32
- 所有社区 PR 贡献者（详见 CHANGELOG）
- 中文化改造：czf0718
