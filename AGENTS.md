# AGENTS.md

## 项目概述

DeepSeek TUI ZH — v0.8.18-32 特别版。基于上游 `Hmbown/DeepSeek-TUI` v0.8.18 中文化版本，完整合并 v0.8.32 所有安全修复、Bug 修复和功能增强。采用单 crate 架构，无 workspace 依赖。

## 仓库

- **源码**: https://github.com/czf0718/DeepSeek-TUI-ZH
- **分支**: `zh-v0.8.19`
- **标签**: `v0.8.18-32`
- **上游**: https://github.com/Hmbown/DeepSeek-TUI (v0.8.32)

## 构建与测试

```bash
# 检查编译
cargo check

# 开发构建
cargo build

# 发布构建
cargo build --release

# 运行测试
cargo test

# 运行特定模块测试
cargo test child_env::
cargo test dependencies::

# 代码规范检查
cargo clippy -- -D warnings
cargo fmt --all -- --check
```

## 架构

单 crate 项目，所有模块在 `src/` 下：

```
src/
├── main.rs              # CLI 入口 + doctor + 所有子命令
├── config.rs            # 配置（8 个 API provider）
├── child_env.rs         # 子进程环境净化（新增）
├── dependencies.rs      # 工具依赖探测（新增）
├── client.rs            # HTTP 客户端
├── client/chat.rs       # Chat Completions + vLLM 修复
├── mcp.rs               # MCP 协议 + HTTP Headers
├── settings.rs          # low_motion 自动检测
├── localization.rs      # 4 语言本地化
├── session_manager.rs   # 会话管理 + turn_meta 修复
├── prompts.rs           # 系统提示词
├── commands/            # 斜杠命令
│   ├── change.rs        # /change（新增）
│   ├── feedback.rs      # /feedback（新增）
│   └── status.rs        # /status（新增）
├── tools/               # 工具系统
│   ├── file.rs          # read_file（PDF + chunked）
│   ├── fetch_url.rs     # SSRF 加固
│   ├── web_search.rs    # Tavily/Bocha 后端
│   ├── shell.rs         # O(1) 刷新
│   ├── spec.rs          # resolve_path 遍历防护
│   ├── js_execution.rs  # Node.js 执行（新增）
│   ├── pandoc_convert.rs # 文档转换（新增）
│   ├── image_ocr.rs     # OCR 工具（新增）
│   ├── image_analyze.rs # Vision 分析（新增）
│   └── notify.rs        # 桌面通知（新增）
├── core/engine/
│   └── tool_setup.rs    # 新工具条件注册
├── snapshot/repo.rs     # 2GB 上限 + 大小估算
├── tui/
│   ├── approval.rs      # 审批模态折叠
│   ├── markdown_render.rs # 下划线标识符修复
│   ├── file_mention.rs  # UTF-8 截断修复
│   ├── session_picker.rs # 选中行高亮
│   ├── onboarding/welcome.rs # 启动空状态
│   ├── translation.rs   # CJK 检测（新增）
│   ├── ui.rs            # Toast 叠加修复
│   └── assets/skills/   # v4-best-practices 技能包
└── utils.rs             # is_symlink_safe + 符号链接限制
```

## 迁移对比（v0.8.18 → v0.8.32）

| 类别 | 数量 | 状态 |
|------|------|------|
| 🔒 安全修复 (P0) | 4/4 | ✅ |
| 🐛 Bug 修复 (P1) | 8/8 | ✅ |
| ✨ 功能增强 (P2) | 17/17 | ✅ |
| 🎨 UX 改进 (P3) | 4/7 | ✅ 核心 |

## 新增文件（13 个源文件）

1. `src/child_env.rs` — 子进程环境净化
2. `src/dependencies.rs` — 工具依赖探测
3. `src/tools/js_execution.rs` — Node.js 代码执行
4. `src/tools/pandoc_convert.rs` — 文档格式转换
5. `src/tools/image_ocr.rs` — tesseract OCR
6. `src/tools/image_analyze.rs` — Vision 模型图像分析
7. `src/tools/notify.rs` — 桌面通知
8. `src/commands/change.rs` — /change 命令
9. `src/commands/feedback.rs` — /feedback 命令
10. `src/commands/status.rs` — /status 命令
11. `src/tui/translation.rs` — CJK 翻译检测
12. `src/tui/assets/skills/v4-best-practices/SKILL.md` — 技能包
13. `README.md` — 项目文档

## 密钥安全

- `.gitignore` 已配置排除 session 文件和构建产物
- 所有跟踪文件中的 `api_key`/`sk-`/`ghp_` 均为测试占位符
- 无真实 API Key、Token 或证书提交
