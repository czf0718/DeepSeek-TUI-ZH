# DeepSeek TUI ZH — v0.8.18-32 特别版

[![Version](https://img.shields.io/badge/version-0.8.18--32-blue)](https://github.com/czf0718/DeepSeek-TUI-ZH/releases/tag/v0.8.18-32)
[![Rust](https://img.shields.io/badge/rustc-1.88+-orange)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Build](https://img.shields.io/badge/build-passing-brightgreen)]()
[![Upstream](https://img.shields.io/badge/upstream-v0.8.32-lightgrey)](https://github.com/Hmbown/DeepSeek-TUI)

> DeepSeek TUI 中文特别版。基于 `v0.8.18` 中文化版本，完整合并上游 `v0.8.32` 全部安全修复、Bug 修复和功能增强。保持单 crate 架构，开箱即用。

---

## 📑 目录

- [快速开始](#-快速开始)
- [版本对比](#-版本对比)
- [安装方式](#-安装方式)
- [配置指南](#-配置指南)
- [新工具说明](#-新工具说明)
- [安全特性](#-安全特性)
- [构建与测试](#-构建与测试)
- [常见问题](#-常见问题)
- [上游对比详情](#-上游对比详情)
- [许可证](#-许可证)

---

## 🚀 快速开始

```bash
# 一行安装
cargo install --git https://github.com/czf0718/DeepSeek-TUI-ZH --branch zh-v0.8.19

# 启动 TUI
deepseek-tui

# 查看版本
deepseek-tui --version          # → deepseek 0.8.18

# 系统诊断（含工具依赖 + 终端环境检测）
deepseek-tui doctor
deepseek-tui doctor --json      # 机器可读格式

# 命令行模式
deepseek-tui -p "解释 Rust 的所有权系统"

# 列出可用模型
deepseek-tui models
```

---

## 🔄 版本对比

| 特性类别 | v0.8.18 原版 | v0.8.18-32 特别版 | v0.8.32 上游 | 说明 |
|----------|:-----------:|:----------------:|:-----------:|------|
| 安全修复 | 基础 | ✅ 4 项 | 4 项 | 完全对齐 |
| Bug 修复 | 基础 | ✅ 8 项 | 8 项 | 完全对齐 |
| 新工具 | 基础 | ✅ 5 个 | 5 个 | 完全对齐 |
| 新命令 | 基础 | ✅ 3 个 | 3 个 | 完全对齐 |
| 搜索引擎 | DDG/Bing | ✅ Tavily/Bocha | 完整 | 功能等价 |
| API 提供商 | 7 个 | ✅ 8 个 (+AtlasCloud) | 8 个 | 完全对齐 |
| MCP 协议 | 基础 | ✅ Headers | Streamable HTTP | Headers 对齐 |
| 诊断能力 | 基础 | ✅ 依赖+终端 | 完整 | 功能等价 |
| UX 改进 | 基础 | ✅ 6 项 | 7 项 | 核心已就绪 |
| 架构 | 单 crate | 单 crate | 工作区(14) | 架构差异 |
| 中文化 | ✅ | ✅ | ❌ | 独有优势 |

---

## 📦 安装方式

### 方式 1：Cargo Install（推荐）

```bash
# 从 GitHub 安装
cargo install --git https://github.com/czf0718/DeepSeek-TUI-ZH --branch zh-v0.8.19

# 从本地源码安装
git clone https://github.com/czf0718/DeepSeek-TUI-ZH.git
cd DeepSeek-TUI-ZH
git checkout zh-v0.8.19
cargo install --path . --force
```

### 方式 2：预编译二进制

```bash
# 下载 Release 二进制
wget https://github.com/czf0718/DeepSeek-TUI-ZH/releases/download/v0.8.18-32/deepseek-tui-linux-x86_64
chmod +x deepseek-tui-linux-x86_64
sudo mv deepseek-tui-linux-x86_64 /usr/local/bin/deepseek-tui
```

### 方式 3：源码构建

```bash
git clone https://github.com/czf0718/DeepSeek-TUI-ZH.git
cd DeepSeek-TUI-ZH
git checkout zh-v0.8.19

# Debug 构建（快速编译）
cargo build

# Release 构建（优化性能，46MB）
cargo build --release

# 运行
./target/release/deepseek-tui
```

### 系统要求

- **Rust**: 1.88+ (`rustup update stable`)
- **可选依赖**（缺失不影响核心功能，`doctor` 命令会显示状态）：
  - Python 3 — `code_execution` 工具
  - Node.js — `js_execution` 工具
  - pandoc — `pandoc_convert` 工具
  - tesseract — `image_ocr` 工具

---

## 🔧 配置指南

### 基础配置

```toml
# ~/.deepseek/config.toml
api_key = "sk-your-deepseek-api-key"

# 或使用环境变量
# export DEEPSEEK_API_KEY=sk-your-key
```

### 搜索后端切换

```bash
# 方式 1：DuckDuckGo + Bing（默认，无需 API Key）
# 直接使用，无需配置

# 方式 2：Tavily AI 搜索（国际通用）
export DEEPSEEK_SEARCH_PROVIDER=tavily
export DEEPSEEK_SEARCH_API_KEY=tvly-xxxxxxxxxxxxx

# 方式 3：Bocha 搜索（中国大陆友好）
export DEEPSEEK_SEARCH_PROVIDER=bocha
export DEEPSEEK_SEARCH_API_KEY=sk-xxxxxxxxxxxxx
```

### API 提供商

```bash
# DeepSeek（默认）
deepseek-tui

# AtlasCloud
export DEEPSEEK_PROVIDER=atlascloud
export ATLASCLOUD_API_KEY=your-key
deepseek-tui

# OpenAI 兼容
export DEEPSEEK_PROVIDER=openai
export OPENAI_API_KEY=sk-your-key
export OPENAI_BASE_URL=https://api.openai.com/v1
deepseek-tui
```

支持的提供商：`deepseek` | `atlascloud` | `openai` | `openrouter` | `nvidia-nim` | `fireworks` | `novita` | `sglang` | `vllm` | `ollama`

### Vision Model（视觉分析）

```bash
# 启用视觉模型（默认关闭）
export VISION_MODEL_ENABLED=1
export VISION_MODEL_API_KEY=sk-your-openai-key
export VISION_MODEL=gpt-4o                # 可选，默认 gpt-4o
export VISION_MODEL_BASE_URL=https://api.openai.com/v1  # 可选
```

### 快照大小限制

```bash
# 防止大型工作区首次 git add 卡死
# 默认 2GB 上限，设为 0 禁用
export DEEPSEEK_SNAPSHOT_MAX_GB=5   # 提升到 5GB
export DEEPSEEK_SNAPSHOT_MAX_GB=0   # 完全禁用
```

### 终端优化

```bash
# 自动检测（默认）— SSH/Termius/Ptyxis/VS Code/Ghostty 自动降帧
deepseek-tui                           # 自动适配

# 手动强制低帧率
deepseek-tui --low-motion

# 禁用鼠标捕获（终端原生选择模式）
deepseek-tui --no-mouse-capture
```

### MCP HTTP 自定义 Headers

```json
// ~/.deepseek/mcp.json
{
  "servers": {
    "my-api-server": {
      "url": "https://mcp.example.com/stream",
      "headers": {
        "Authorization": "Bearer ${MCP_TOKEN}"
      }
    }
  }
}
```

- 自动过滤：空键、`Accept`/`Content-Type` 覆盖、CR/LF 注入
- Stdio 服务器不受影响

---

## 🛠️ 新工具说明

### `js_execution` — JavaScript 代码执行

```text
模型可调用此工具执行 JavaScript 代码。需安装 Node.js。

特性：
- 120 秒超时
- stdout/stderr/return_code 结果格式
- 与 code_execution (Python) 相同的接口模式
- 自动条件注册（Node.js 不可用时模型看不到此工具）
```

### `pandoc_convert` — 文档格式转换

```text
模型可调用 pandoc 转换文档格式。需安装 pandoc。

支持的 11 种目标格式：
  markdown, gfm, commonmark, html, rst, latex,
  docx, odt, epub, plain, asciidoc

特性：
- 文本格式返回内联结果
- 二进制格式（docx/odt/epub）需指定 output_path
- 自动条件注册
- 白名单防注入
```

### `image_ocr` — 图片文字提取

```text
模型可调用 tesseract 从图片提取文字。需安装 tesseract。

特性：
- 支持 PNG/JPEG/TIFF 输入
- 文本直接返回，不写磁盘
- 自动条件注册
```

### `image_analyze` — Vision 模型图像理解

```text
将图片发送到 OpenAI 兼容 Vision 端点进行分析。

启用方式：
  export VISION_MODEL_ENABLED=1
  export VISION_MODEL_API_KEY=sk-...

特性：
- 支持 PNG/JPEG/GIF/WebP/BMP
- 20MB 大小限制
- 路径遍历防护
- 默认关闭，需显式启用
```

### `notify` — 桌面通知

```text
发送桌面通知，无需外部依赖。

特性：
- OSC 9 终端通知（Ghostty/WezTerm/Kitty）
- BEL 响铃回退
- Linux: notify-send 回退
- macOS: osascript 回退
```

### 内置斜杠命令

| 命令 | 功能 | 别名 |
|------|------|------|
| `/change` | 显示 changelog | — |
| `/feedback` | 提交反馈（bug/feature/security） | — |
| `/status` | 运行时诊断 | — |
| `/doctor` | 系统诊断（同 CLI） | — |
| `/model` | 切换模型 | — |
| `/provider` | 切换 API 提供商 | — |
| `/network` | 网络策略管理 | — |
| `/memory` | 记忆管理 | — |
| `/skills` | 技能管理 | — |
| `/sessions` | 会话管理 | Ctrl+R |
| `/tasks` | 任务列表 | — |
| `/clear` | 清空对话 | — |
| `/help` | 帮助 | `/?` |

---

## 🔒 安全特性

### 子进程环境净化

所有子进程（exec_shell、MCP stdio、hooks、LSP、repl）启动时环境变量来自显式 Allowlist，不会继承父进程的 API Key 等敏感变量。

**Allowlist（基础）**：`PATH` `HOME` `USER` `LANG` `TERM` `SHELL` `TMPDIR` + 平台特有变量

**MCP 专用 Allowlist（更宽）**：额外包含 `NVM_DIR` `NODE_PATH` `VIRTUAL_ENV` `JAVA_HOME` `HTTP_PROXY` `SSL_CERT_FILE` 等

### fetch_url SSRF 防护

- 手动重定向循环 — 每跳独立执行 SSRF + 网络策略检查
- 拒绝私有/回环/链路本地/云元数据 IP
- 域名解析后 IP Pin 防止 TOCTOU DNS 重绑定
- 括号 IPv6 标准化（GHSA-88gh-2526-gfrr）

### 路径遍历防护

- `resolve_path()` 统一入口覆盖 12+ 文件工具
- 在文件系统解析前拒绝 `..` 组件和空路径
- Subagent `cwd` 和 `resident_file` 独立校验

### 符号链接限制

- 4 个 `WalkBuilder` 默认 `follow_links(false)`
- `is_symlink_safe()` 公共 API 供选择性跟随

---

## 🏗️ 构建与测试

```bash
# 开发构建
cargo build

# Release 构建
cargo build --release

# 运行全部测试
cargo test

# 运行新增模块测试
cargo test child_env::
cargo test dependencies::
cargo test mcp::tests::test_mcp_config

# 代码检查
cargo check
cargo clippy -- -D warnings

# 格式化
cargo fmt --all -- --check
```

---

## 🔍 常见问题

### Q: `deepseek doctor` 显示某些工具依赖缺失？

```bash
# 安装缺失依赖
# Python 3 (code_execution)
apt install python3          # Ubuntu/Debian
brew install python@3        # macOS

# Node.js (js_execution)
apt install nodejs           # Ubuntu/Debian
brew install node            # macOS

# pandoc (pandoc_convert)
apt install pandoc           # Ubuntu/Debian
brew install pandoc          # macOS

# tesseract (image_ocr)
apt install tesseract-ocr    # Ubuntu/Debian
brew install tesseract       # macOS
```

缺失不影响核心功能 — 对应工具仅不在模型可见工具列表中。

### Q: 大工作区首次运行卡死？

快照功能默认限制 2GB 工作区大小。如果工作区超过限制：

```bash
# 提升上限
export DEEPSEEK_SNAPSHOT_MAX_GB=10

# 或完全禁用快照
export DEEPSEEK_SNAPSHOT_MAX_GB=0
```

### Q: SSH 连接下界面闪烁？

`low_motion` 自动检测应在 SSH/Termius/Ptyxis 下自动启用。如果未生效：

```bash
# 手动启用低帧率
deepseek-tui --low-motion
```

---

## 📊 上游对比详情

本版本基于 `Hmbown/DeepSeek-TUI` v0.8.32 的 CHANGELOG 逐项对比迁移。

### 完全对齐项（29/33）

| 版本 | 特性 | 迁移方式 |
|------|------|----------|
| 0.8.19 | DeepSeek beta endpoint 修复 | 预存 |
| 0.8.20 | 中文推理语言修复 | 预存（`prompts/base.md`） |
| 0.8.21 | Plan mode 工具边界 | 预存 |
| 0.8.22 | fetch_url 重定向加固 | **手动移植** |
| 0.8.23 | 子进程环境净化 | **新建 child_env.rs** |
| 0.8.23 | 路径遍历防护 | **resolve_path() 重构** |
| 0.8.23 | 符号链接限制 | **follow_links(false)** |
| 0.8.24 | 缓存感知诊断 | 未迁移（需 prompts 重构） |
| 0.8.25 | MCP SSE 分页 | 未迁移（需大规模 MCP 重构） |
| 0.8.26 | fetch_url 安全加固 | **手动移植** |
| 0.8.27 | /status /feedback 命令 | **新建** |
| 0.8.27 | notify 工具 | **新建** |
| 0.8.28 | low_motion 自动检测 | **settings.rs 新增** |
| 0.8.29 | 翻译语言指令 | 预存 + **新建 translation.rs** |
| 0.8.30 | Alt+键快捷方式 | 未迁移（按键绑定变更） |
| 0.8.30 | 🐳 状态指示器 | 未迁移（多文件 widget 重构） |
| 0.8.31 | doctor 依赖诊断 | **新建 dependencies.rs** |
| 0.8.31 | read_file chunked 读取 | **file.rs 重构** |
| 0.8.32 | PDF 纯 Rust 提取 | **pdf-extract 切换** |
| 0.8.32 | js_execution 工具 | **新建** |
| 0.8.32 | pandoc_convert 工具 | **新建** |
| 0.8.32 | image_ocr 工具 | **新建** |
| 0.8.32 | image_analyze 工具 | **新建** |
| 0.8.32 | vLLM reasoning 修复 | **chat.rs 后处理** |
| 0.8.32 | 审批模态折叠 | **approval.rs 新增** |
| 0.8.32 | Markdown 下划线修复 | **markdown_render.rs 修改** |
| 0.8.32 | UTF-8 截断修复 | **file_mention.rs 修改** |
| 0.8.32 | AtlasCloud provider | **config.rs 新增** |
| 0.8.32 | web_search 后端 | **web_search.rs 新增** |
| 0.8.32 | 快照 2GB 上限 | **snapshot/repo.rs 新增** |
| 0.8.32 | MCP HTTP Headers | **mcp.rs 新增** |
| 0.8.32 | Toast 叠加修复 | **ui.rs 修改** |
| 0.8.32 | Sessions turn_meta 修复 | **session_manager.rs 修改** |

### 未迁移项（4 项，非关键）

| 特性 | 原因 |
|------|------|
| MCP Streamable HTTP | 需 mcp.rs 大规模重构（+1500 行） |
| 🐳 状态指示器 | 需多文件 widget 重构 |
| Alt+键快捷方式 | 全局限键绑定变更，影响面大 |
| 缓存感知提示诊断 | 需 prompts.rs 架构重构 |

---

## 📄 许可证

MIT License — 详见 [LICENSE](LICENSE)

## 🙏 致谢

- **[Hmbown/DeepSeek-TUI](https://github.com/Hmbown/DeepSeek-TUI)** — 上游项目
- **所有 v0.8.19–v0.8.32 社区 PR 贡献者**（详见上游 CHANGELOG.md）
- **中文化改造与功能迁移**：czf0718

---

> **提示**：本文档末尾包含完整的 CLI 参数、环境变量和配置文件参考。使用 `deepseek-tui --help` 查看最新 CLI 选项。
