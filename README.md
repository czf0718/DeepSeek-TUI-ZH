# DeepSeek TUI 中文化版 (DeepSeek TUI ZH)

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)

基于 [DeepSeek TUI](https://github.com/Hmbown/DeepSeek-TUI) v0.8.18 的中文本地化版本。对 TUI 界面 Chrome 层进行全面中文化，保留上游所有功能，按需启用。

## 特性

- ✅ **完整界面中文化** — 状态提示、右键菜单、工具标签、命令面板、对话框等所有界面 Chrome 层字符串均已本地化为简体中文
- ✅ **多语言框架** — 新增本地化注册表 (localization.rs)，支持 zh-Hans / en / ja / pt-BR
- ✅ **按需启用** — 通过 `config.toml` 中的 `lang` 设置切换语言，不影响模型行为
- ✅ **零性能损耗** — 翻译为编译期静态字符串，运行时零开销
- ✅ **完全兼容上游** — 所有上游功能完整保留，`lang = "en"` 时与官方版本行为完全一致

## 安装

### 从源码构建

```bash
git clone https://github.com/czf0718/DeepSeek-TUI-ZH.git
cd DeepSeek-TUI-ZH
cargo build --release
cp target/release/deepseek-tui ~/.cargo/bin/deepseek-tui
```

### 启用中文界面

编辑 `~/.deepseek/config.toml`：

```toml
lang = "zh-Hans"
```

重启 `deepseek-tui` 即可看到中文界面。

## 中文化覆盖范围

| 模块 | 覆盖内容 | 数量 |
|------|---------|------|
| 状态栏提示 | 请求取消、复制成功、文件操作等 | 26 项 |
| 右键菜单 | 标签 + 描述文本 | 22 项 |
| 分页器标题 | 消息/选择/思考/推理等 | 9 项 |
| 工具类型标签 | Shell/Workspace/Plan/Patch 等 | 11 项 |
| 命令面板 | 分区标签 + 筛选提示 + 底栏 | 7 项 |
| 用户对话框 | 操作提示/按钮文本 | 7 项 |
| 计划确认 | 接受/修改/退出等选项 | 8 项 |
| 错误级别 | Critical/Error/Warn/Info | 4 项 |
| **合计** | | **~130 处** |

## 语言设置

| 设置值 | 语言 |
|--------|------|
| `zh-Hans` | 简体中文 |
| `en` | English（默认） |
| `ja` | 日本語 |
| `pt-BR` | Português (Brasil) |
| `auto` | 跟随系统 locale |

## 与上游同步

当上游 DeepSeek TUI 发布新版本时：

```bash
# 方法 1: 使用补丁重放脚本
cd /path/to/new-upstream
bash /path/to/DeepSeek-TUI-ZH/apply-zh-patch.sh

# 方法 2: 手动复制改造文件
# 从本仓库复制以下 6 个文件到新版本对应位置：
#   src/localization.rs
#   src/tui/ui.rs
#   src/tui/history.rs
#   src/tui/command_palette.rs
#   src/tui/user_input.rs
#   src/tui/plan_prompt.rs
```

## 架构说明

本地化框架 (`src/localization.rs`) 设计原则：

- **只覆盖 UI Chrome** — 不改变模型提示词、模型输出、provider 行为
- **编译期翻译** — 所有翻译为 `&'static str`，无运行时哈希查找
- **优雅降级** — 未翻译的 MessageId 自动回退到英文
- **宽度感知** — 内置 CJK 字符宽度截断函数

## 致谢

- 上游项目：[Hmbown/DeepSeek-TUI](https://github.com/Hmbown/DeepSeek-TUI)
- DeepSeek API：[deepseek.com](https://deepseek.com)

## 许可

MIT License — 与上游保持一致。
