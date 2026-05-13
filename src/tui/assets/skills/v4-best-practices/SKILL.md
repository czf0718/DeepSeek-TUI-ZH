---
name: v4-best-practices
description: V4 workflow best practices for multi-step thinking-mode tasks
allowed-tools: diagnostics, list_dir, read_file, grep_files, git_status, git_diff
---

# DeepSeek V4 Best Practices

When this skill is active, follow these V4-specific workflow rules for
multi-step thinking-mode tasks. Each rule maps to a concrete observable
failure class.

## Rules

### 1. Decomposition before execution
For multi-step tasks, break the work into concrete, verifiable steps before
taking any action. The sidebar Plan/Todos/Tasks panels should always show the
current state.

**Failure signature**: The agent thrashes between tools without making visible
progress, or the sidebar panels remain empty while work proceeds.

### 2. Verification after every tool call
After every tool call that produces a result, verify before proceeding:
- File reads: confirm the line numbers match what you read
- Shell commands: check stdout, not just exit code
- Search results: confirm the match is what you expected

**Failure signature**: The agent applies a patch to the wrong line, or claims
a command succeeded without checking its output.

### 3. Batch independent operations
When two tool calls don't depend on each other, batch them into the same
turn. The dispatcher runs parallel tool calls simultaneously.

**Failure signature**: The agent reads files one by one serially when
multiple reads could have been batched, extending the session and consuming
more context.
