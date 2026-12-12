# Zed 扩展能力边界

> 基线：本机 Zed 1.30.2；`zed_extension_api` 0.7.0；参考 Zed main 分支的 manifest、extension host、WIT 与文档。
> 目的：给出“zen-verilog 能做什么/不能做什么”的宿主级证据，避免把实现难度误判为可行性。
> **范围：zen-verilog 只覆盖 Verilog / SystemVerilog；VHDL 相关能力不在本方案范围。**
> 更新：后续新增 BSV、VHDL、Tcl、XDC 的 grammar 级识别与高亮；VHDL 的工程/校验能力仍不在范围内。

## 1. 结论先行

Zed 扩展是 **声明式语言扩展 + 受限 WASM 逻辑 + 外部进程** 的组合，不是 VS Code 那样的通用 UI 插件宿主。

- 能声明：语言、grammar、queries、snippets、语言服务器、主题、图标、slash command、MCP context server、DAP、language model provider。
- 能执行：语言服务器命令、受限的 `process::Command`、下载文件、安装 npm 包（均受 capabilities 约束）。
- 不能执行：注册命令面板项、创建 TreeView/Webview/Panel、贡献设置/快捷键/菜单、直接写文件、读目录、监听文件、写剪贴板、创建自定义诊断集合。

因此：**one-verilog 的编辑核心可以迁移，工作流外壳不能。**

## 2. `extension.toml` 能声明什么

Zed main 的 `ExtensionManifest` 字段（`crates/extension/src/extension_manifest.rs`）：

| 字段 | 用途 | 对 one-verilog 的意义 |
|---|---|---|
| `id` / `name` / `version` / `schema_version` | 扩展元数据 | 必需 |
| `description` / `repository` / `authors` | 元数据 | 必需 |
| `lib` | Rust/WASM 库 | 本扩展需要 |
| `languages` | 语言目录（自动发现 `languages/*/config.toml`）| Verilog/SV 等 |
| `grammars` | Tree-sitter 仓库 + rev | 语法高亮/结构 |
| `language_servers` | LSP 声明 | Verible/slang/自定义 LSP |
| `context_servers` | MCP server 声明 | AI 工程上下文 |
| `slash_commands` | Agent 面板命令 | CLI 文本输出入口 |
| `snippets` | 片段文件列表（字符串或数组）| 3 组片段 |
| `themes` / `icon_themes` | 主题/图标 | 非重点 |
| `debug_adapters` / `debug_locators` | DAP | 可选：仿真调试 |
| `language_model_providers` | 模型提供方 | 非重点 |
| `capabilities` | 进程/下载/npm 能力声明 | 工具安装/Node LSP 需要 |

**没有** `commands`、`menus`、`keybindings`、`configuration`、`views`、`panels`、`webviews`、`task_definitions` 等字段。

## 3. `Extension` trait 能做什么

`zed_extension_api` 0.7.0 的 trait 方法（`src/extension_api.rs`）：

| 方法 | 用途 |
|---|---|
| `language_server_command` | 返回 LSP 启动命令 |
| `language_server_initialization_options` | LSP 初始化参数 |
| `language_server_workspace_configuration` | LSP workspace 配置 |
| `language_server_additional_*` | 给其它 LSP 注入参数 |
| `label_for_completion` / `label_for_symbol` | 自定义补全/符号标签 |
| `complete_slash_command_argument` / `run_slash_command` | Agent 斜杠命令 |
| `context_server_command` / `context_server_configuration` | MCP 服务器 |
| `suggest_docs_packages` / `index_docs` | 文档索引 |
| `get_dap_binary` / `dap_request_kind` / `dap_config_to_scenario` / `dap_locator_*` | 调试适配器 |

**没有** `run_command`、`register_view`、`show_panel`、`open_webview`、`write_file`、`read_directory`、`set_clipboard`、`publish_diagnostics` 等通用宿主方法。

## 4. WASM 里能访问什么

### 4.1 Worktree / Project

`wit/since_v0.4.0/extension.wit`：

| API | 能力 |
|---|---|
| `worktree.id()` | worktree ID |
| `worktree.root_path()` | 根路径 |
| `worktree.read_text_file(path)` | 读指定文本文件 |
| `worktree.which(binary)` | 在 PATH 查找二进制 |
| `worktree.shell_env()` | shell 环境 |
| `project.worktree_ids()` | 项目内 worktree 列表 |

**没有**：`read_dir`、`write_file`、`rename`、`delete`、`watch`、`stat`（除通过外部进程）。

这意味着：

- 可以读 `verible.filelist`、`.xpr` 等已知文件；
- 不能扫描目录、不能生成文件、不能监听变化；这些必须交给 Node LSP/CLI。

### 4.2 进程、下载、npm

| API | 能力 | 约束 |
|---|---|---|
| `process::Command` | 执行子进程并收集 stdout/stderr | manifest `capabilities` + 用户 `granted_extension_capabilities` |
| `download_file` | 下载并解压到扩展工作目录 | 同上 |
| `npm_install_package` | 安装 npm 包 | 同上 |
| `node_binary_path` | 获取 Zed 使用的 Node | 无额外能力 |

默认 `granted_extension_capabilities` 是通配（`process:exec *`、`download_file *`、`npm:install *`），但企业/用户可以收紧；扩展必须在 manifest 里精确声明自己需要的能力。

### 4.3 设置读取

`get_settings(path, category, key)` 可以读 Zed 设置；`LanguageSettings` 只暴露 `tab_size`，`LspSettings` 暴露 `binary.path/arguments/env`、`initialization_options`、`settings`。

**不能贡献设置 schema、默认值或设置 UI。** 用户必须自己写 `settings.json`。

## 5. 语言、语法、snippets

### 5.1 语言配置

`languages/<lang>/config.toml` 支持：`name`、`grammar`、`path_suffixes`、`line_comments`、`block_comment`、`tab_size`、`hard_tabs`、`brackets`、`autoclose_before`、`word_characters`、`increase_indent_pattern`、`decrease_indent_pattern(s)`、`first_line_pattern`、`debuggers` 等。

Tree-sitter queries：`highlights.scm`、`brackets.scm`、`indents.scm`、`outline.scm`、`injections.scm`、`overrides.scm`、`textobjects.scm`、`redactions.scm`、`runnables.scm`。

### 5.2 Snippets

`extension.toml` 顶层 `snippets = ["./snippets/verilog.json", ...]`；文件格式是 VS Code 风格 JSON（name → `{prefix, body, description}`）。

限制：只使用第一个 prefix；只支持 JSON；不支持 VS Code 的 `scope` 字段。

## 6. 语言服务器与格式化

### 6.1 LSP

扩展声明 `[language_servers.<id>]`，Rust 返回 `Command`；Zed 负责启动、JSON-RPC、诊断、补全、hover、定义、引用、符号、rename、code action、workspace edit、格式化等标准能力。

支持多服务器；可按语言配置 `language_servers` 列表与优先级；支持 `opt_in_languages`。

### 6.2 格式化

两条路：

1. `formatter = "language_server"`：使用 LSP 的 `textDocument/formatting` / `rangeFormatting`。
2. `formatter = { external = { command = "...", arguments = [...] } }`：外部命令，从 stdin 读 buffer；不支持 range formatting。

扩展**不能**贡献 `languages.<lang>.formatter` 默认值；用户必须写 settings。

### 6.3 已核实的能力

| 服务器 | 格式化 | 导航/诊断 | 备注 |
|---|---|---|---|
| Verible LS | 全文 + range | definition/references/documentSymbol/highlight/codeAction/rename/diagnostic；hover 可选 | `verilog-language-server.cc` |
| slang-server | 取决于版本 | 诊断/补全/hover/定义等 | 上游 zed-verilog-extension 已接入 |

结论：Verilog/SV 格式化可直接用 Verible，不需要额外 formatter。

## 7. 任务（Tasks）

Zed 任务来源：

1. 全局 `~/.config/zed/tasks.json`；
2. 项目 `.zed/tasks.json`；
3. oneshot；
4. **语言扩展自带** `languages/<lang>/tasks.json`。

第 4 条很关键：扩展可以把 CLI 子命令作为任务暴露在 `task::Spawn` 模态里，使用 `$ZED_FILE`、`$ZED_WORKTREE_ROOT`、`$ZED_SELECTED_TEXT`、`$ZED_SYMBOL` 等变量。

限制：

- 入口是任务模态，不是命令面板；
- 输出在终端，不进入 Problems；
- 任务模板是静态 JSON，不能动态查询工程模型；动态任务需 CLI 写 `.zed/tasks.json`；
- 没有“任务完成后的编辑器回调”。

## 8. Slash commands、MCP、DAP

| 机制 | 能力 | 限制 |
|---|---|---|
| Slash command | 在 Agent 面板运行，返回文本/分段 | 不是编辑器命令；不能直接改 buffer |
| MCP context server | 向 Agent 暴露 tools/resources | 需要 Agent 调用；不是命令面板 |
| DAP | 调试适配器/locator | one-verilog 没有对应功能；可选 |
| Language model provider | 模型提供方 | 非重点 |

## 9. 信任、远程、多根

- **Restricted Mode**：未信任 worktree 时，Zed 不解析项目 settings、不应用项目任务、不安装/启动语言服务器/MCP。one-verilog 的受限工作区行为可大致对齐。
- **Remote**：Zed 远程开发把扩展传播到远端，LSP/任务/终端在远端执行；本地只跑 UI/Tree-sitter。one-verilog 的 remote 语义可对齐。
- **多根**：`Worktree` 维度存在，LSP 按 worktree 启动；扩展可拿到 root_path。但扩展全局状态、CLI 需要自己按根隔离。

## 10. 硬边界清单

| 能力 | Zed 是否提供 | 影响的 one-verilog 功能 |
|---|---|---|
| 命令面板注册 | 否 | 62 个 `hdlToolkit.*` 命令 |
| 编辑器右键菜单/标题栏按钮 | 否 | Generate/Copy/Insert、UCF 保存 |
| TreeView | 否 | Project Hierarchy、Project Files |
| Webview/Panel | 否 | Waveform、Vivado Help |
| 设置 schema/默认值/UI | 否 | 上游 66 / zen 54 个设置键 |
| 快捷键贡献 | 否 | F7 跳转等 |
| 状态栏/进度/输出通道 | 否 | Doctor、安装、校验状态 |
| 剪贴板写入 | 否 | Copy Instantiation |
| 直接 buffer 编辑 | 否（仅 LSP WorkspaceEdit）| Insert Preview |
| 文件写入/目录枚举/监听 | 否（仅外部进程）| 工程扫描、生成保存 |
| 自定义诊断集合 | 否（仅 LSP）| 7 后端校验聚合 |
| 动态任务提供 | 否（仅静态语言 tasks.json）| 按工程生成任务 |
| `vscode.lm` 等价 | 否（用 MCP/Agent）| Copilot projectContext |

## 11. 对 zen-verilog 的直接推论

1. **语言层可以做得很像**：语法、snippets、LSP、格式化、诊断都能原生。
2. **工程层必须外置**：索引、生成、校验、Vivado/UCF/波形都需要 Node LSP/CLI。
3. **UI 层不要承诺**：树、面板、命令面板、设置 UI 在扩展 API 内没有对应物。
4. **测试策略要变**：没有 VS Code Extension Host 等价物；以 LSP/CLI 协议测试 + Zed 手动验收为主。
5. **版本敏感**：Zed 扩展 API 仍在演进；上述结论以 1.30.2 / API 0.7.0 为准，实施前需复核。

## 12. 参考链接

- [Zed Language Extensions](https://zed.dev/docs/extensions/languages)
- [Zed Snippets](https://zed.dev/docs/extensions/snippets)
- [Zed Tasks](https://zed.dev/docs/tasks)
- [Zed Configuring Languages](https://zed.dev/docs/configuring-languages)
- [Zed Extension Capabilities](https://zed.dev/docs/extensions/capabilities)
- [Zed Remote Development](https://zed.dev/docs/remote-development)
- [Zed Trusted Worktrees](https://zed.dev/docs/worktree-trust)
- [zed_extension_api 0.7.0](https://docs.rs/zed_extension_api/0.7.0/zed_extension_api/)
- [Zed extension manifest 源码](https://github.com/zed-industries/zed/blob/main/crates/extension/src/extension_manifest.rs)
- [Zed extension host 源码](https://github.com/zed-industries/zed/blob/main/crates/extension_host/src/extension_host.rs)
- [Verible LS 源码](https://github.com/chipsalliance/verible/tree/master/verible/verilog/tools/ls)
