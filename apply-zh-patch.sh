#!/bin/bash
# =============================================
# DeepSeek TUI 中文化补丁 — 重放脚本
# 用法: cd /path/to/deepseek-tui && bash apply-zh-patch.sh
# =============================================
set -e

PATCH_DIR="$(cd "$(dirname "$0")" && pwd)"
echo "→ 应用 DeepSeek TUI 中文化补丁…"
echo "  源目录: $PATCH_DIR"

# 1. localization.rs — 本地化注册表 (MessageId + 翻译)
if [ -f "$PATCH_DIR/src/localization.rs" ]; then
    cp "$PATCH_DIR/src/localization.rs" src/localization.rs
    echo "  ✓ src/localization.rs"
else
    echo "  ✗ src/localization.rs 未找到"
fi

# 2. tui/ui.rs — 状态消息 / 右键菜单 / 分页器
if [ -f "$PATCH_DIR/src/tui/ui.rs" ]; then
    cp "$PATCH_DIR/src/tui/ui.rs" src/tui/ui.rs
    echo "  ✓ src/tui/ui.rs"
else
    echo "  ✗ src/tui/ui.rs 未找到"
fi

# 3. tui/history.rs — 工具标签 / 错误级别
if [ -f "$PATCH_DIR/src/tui/history.rs" ]; then
    cp "$PATCH_DIR/src/tui/history.rs" src/tui/history.rs
    echo "  ✓ src/tui/history.rs"
else
    echo "  ✗ src/tui/history.rs 未找到"
fi

# 4. tui/command_palette.rs — 分区标签 / 底栏提示
if [ -f "$PATCH_DIR/src/tui/command_palette.rs" ]; then
    cp "$PATCH_DIR/src/tui/command_palette.rs" src/tui/command_palette.rs
    echo "  ✓ src/tui/command_palette.rs"
else
    echo "  ✗ src/tui/command_palette.rs 未找到"
fi

# 5. tui/user_input.rs — 对话框标签
if [ -f "$PATCH_DIR/src/tui/user_input.rs" ]; then
    cp "$PATCH_DIR/src/tui/user_input.rs" src/tui/user_input.rs
    echo "  ✓ src/tui/user_input.rs"
else
    echo "  ✗ src/tui/user_input.rs 未找到"
fi

# 6. tui/plan_prompt.rs — 计划确认
if [ -f "$PATCH_DIR/src/tui/plan_prompt.rs" ]; then
    cp "$PATCH_DIR/src/tui/plan_prompt.rs" src/tui/plan_prompt.rs
    echo "  ✓ src/tui/plan_prompt.rs"
else
    echo "  ✗ src/tui/plan_prompt.rs 未找到"
fi

echo "→ 构建并安装…"
cargo build --release
cp target/release/deepseek-tui ~/.cargo/bin/deepseek-tui

echo "→ 完成。确认配置文件 ~/.deepseek/config.toml 中 lang = \"zh-Hans\""
deepseek-tui --version