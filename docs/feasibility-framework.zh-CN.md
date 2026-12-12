# zen-verilog 可行性框架

> 基线：one-verilog 0.1.0、zed-verilog-extension 0.0.19、Zed 1.30.2、`zed_extension_api` 0.7.0。
> 性质：可行性研究，不包含实现。所有结论都以“当前 Zed 扩展模型”为边界；Zed 上游若新增 UI/命令 API，结论需要重评。
> **范围：只含 Verilog / SystemVerilog；VHDL 支持（VHDL-LS、VHDL formatter、VHDL 工程模型、VHDL 校验/仿真后端）已剔除。**
> 更新：后续已为 BSV、VHDL、Tcl、XDC 增加 grammar 级识别与高亮（仅编辑层；无专用 LSP/片段/格式化）。本文的“不含 VHDL”指完整工程能力，不指高亮。
> 归档说明：本文是 2026-12-02 可行性阶段文档；当前 zen-verilog 已实现 Verilog/SV 的语法、snippets、LSP 与格式化，实现说明见根 README。

## 0. 结论摘要

### 0.1 三句话

1. **纯 Zed 扩展无法 1:1 复刻 one-verilog。** 不是工作量问题，而是宿主能力缺失：Zed 扩展不能注册命令面板项、不能创建 TreeView/Webview/Panel、不能贡献设置 schema/快捷键/右键菜单，也不能直接写文件或操作剪贴板。
2. **“薄扩展 + Node LSP/CLI 伴随进程”可以把大部分功能做出来。** 语言、语法、snippets、LSP、格式化、语言任务可以原生落地；工程索引、例化、校验、UCF/Vivado、波形/SVA 可通过伴随进程补齐。
3. **产品目标必须从“1:1 移植”改成“分层等价”。** 建议先做 1–2 周 M0 技术验证；确认接受“task modal / code action / 外部窗口”这些交互差异后，再投入 Tier 1–4。

### 0.2 覆盖度口径

| 口径 | 结果 | 说明 |
|---|---:|---|
| 纯扩展可原生声明/实现 | 约 5% 命令面 | 仅语言、snippets、LSP 启动、语言任务等声明式能力 |
| 原生或 Zed 机制重构后等价 | 约 15% 命令面 | 例如重启语言服务、打开日志、打开工程目录 |
| 存在可行实现路径（含伴随进程） | 约 92% 命令面 | 57/62；但不等于交互等价 |
| 功能可实现（接受降级） | 约 80%–90% | 仅按 Verilog/SV 范围计；VHDL 已剔除 |
| 与 one-verilog 交互等价（估计） | 约 30%–40% | 主要在编辑、导航、诊断、格式化；层级树/波形面板/命令面板不可等价 |
| 1:1 UI 与工作流 | 0% | 需要 Zed 上游新增扩展 API，或改为独立应用 |

> 62 个命令中：A 类 3 个、B 类 6 个、C 类 48 个、D 类 5 个（见 `command-feasibility.csv`）。C 类“有路径”不等于“体验相同”，大量 C 类只能通过终端任务或 code action 完成。以上覆盖度均按 zen 范围（Verilog/SV）统计。

### 0.3 推荐架构

**薄 Rust/WASM 扩展 + 原生语言服务器 + 一个 Node/TypeScript 伴随 LSP + 一个 Node/TypeScript CLI + 可选 MCP server。**

```text
Zed
├── zen-verilog extension (Rust/WASM, 薄层)
│   ├── languages/ grammars/ queries/ snippets/  (声明式)
│   ├── language_servers: verible / slang (可选)
│   ├── languages/<lang>/tasks.json (语言任务模板)
│   └── 启动 zen-verilog-lsp / zen-verilog CLI
├── zen-verilog-lsp (Node/TS, 随扩展分发)
│   ├── 项目索引与跨文件语义（复用 one-verilog core）
│   ├── 诊断聚合、code action、range formatting
│   ├── 例化/testbench/UCF 的 WorkspaceEdit
│   └── Tcl/XDC/SDC completion + hover
├── zen-verilog CLI (Node/TS)
│   ├── hierarchy / xpr / audit / compile db
│   ├── waveform/SVA 导出、pin check、doctor/install
│   └── 写 .zed/tasks.json、生成文件
└── optional: MCP context server（给 Zed Agent 提供工程上下文）
```

为什么是 Node：one-verilog 的核心模块大多不依赖 `vscode`（见 §2.3）；Zed 扩展 API 提供 `node_binary_path` 与 `npm_install_package`，可把 TS 核心打包成 LSP/CLI，避免为每个平台编译原生二进制。

---

## 1. 评估方法与判定规则

### 1.1 四级能力模型

| 级别 | 名称 | 含义 |
|---|---|---|
| **L4** | 原生等价 | Zed 内置行为或扩展声明式配置即可完成，交互基本一致 |
| **L3** | 重构等价 | 用 Zed 原生机制（LSP / 语言任务 / 设置）完成，交互有差异但闭环在编辑器内 |
| **L2** | 伴随进程 | 需要 CLI 或自定义 LSP；结果可在 Zed 内使用，但入口/预览/反馈是终端或 code action |
| **L1** | 外部流程 | 需要浏览器、系统查看器、Vivado GUI 或手工复制，Zed 内无法闭环 |
| **L0** | 不可行 | 依赖 Zed 不提供的宿主 API，且没有合理替代 |

### 1.2 四道可行性闸门

对每个功能域依次检查：

| 闸门 | 问题 | 失败后果 |
|---|---|---|
| **G1 能力存在** | Zed 是否有对应 API/manifest 字段/LSP 机制？ | 直接 L0；只能改产品形态或推动上游 |
| **G2 交互闭环** | 用户能否不离开 Zed 完成“触发 → 预览 → 应用 → 撤销”？ | 降为 L1/L2；体验显著降级 |
| **G3 行为契约** | 取消、超时、版本变化、原子写、多根隔离、信任模式能否保持？ | 功能“有”但不可用于生产；需要额外测试与重构 |
| **G4 经济性** | 能复用多少 one-verilog 核心？维护面多大？ | 成本过高，建议缩小范围或放弃 |

### 1.3 判定等级

| 判定 | 条件 | 含义 |
|---|---|---|
| **A 直接移植** | G1–G4 全过，L4 | 主要是声明式配置或 Zed 内置行为 |
| **B 重构移植** | G1–G3 过，G4 可接受，L3 | 换交互但仍在 Zed 内闭环，例如 LSP 格式化、语言任务 |
| **C 伴随实现** | G1 仅通过 CLI/自定义 LSP 满足，G2 部分，G3 可实现 | 功能可达，但入口/预览/反馈降级 |
| **D 不可行** | G1 或 G2 失败 | 纯扩展内没有合理路径；需外部应用或上游 API |

### 1.4 工作量标尺

| 标尺 | 量级 | 典型工作 |
|---|---|---|
| **S** | ≤ 3 人日 | 配置、模板、单命令包装 |
| **M** | 1–2 人周 | CLI 子命令、LSP 单能力、测试 |
| **L** | 3–5 人周 | 跨文件索引、生成器、诊断聚合、复杂 UI 替代 |
| **XL** | > 5 人周 | 波形渲染、Vivado 自动化、全量行为契约 |

---

## 2. one-verilog 功能面

### 2.1 量化画像

| 维度 | 数据 |
|---|---|
| 版本 | 0.1.0（2026-12-02 语义化版本重置）|
| 源文件 | 约 **62,826 行** TypeScript |
| 测试 | 约 **30,996 行** |
| 命令 | **62** 个 manifest 命令（另有内部命令）|
| 设置 | **54** 个（zen 范围；上游 66，含 12 个 VHDL 专属键）|
| 语言 ID | **7** 个：Verilog、SystemVerilog、JWave（JSON）、Tcl、XDC、SDC、UCF |
| 视图/面板 | **4** 类：Project Hierarchy、Project Files、Waveform Panel/Editor、Vivado Help |
| 语言服务 | **1** 族：Verible（Verilog/SV）|
| 校验后端 | **7** 个：verible-syntax、verible-lint、xvlog、vlog、iverilog、verilator、slang |
| 代码片段 | 2 组：Verilog、SystemVerilog |
| 内置工具 | macOS arm64 内置 Verible；Vivado 2024.2 离线帮助数据 |

> 源码/测试为上游总量；其余计数为剔除 VHDL 后的 zen 范围。上游对应数字：语言 ID 8、语言服务 2、校验后端 10、snippets 3、设置 66。

### 2.2 功能域清单

| # | 功能域 | 关键能力 | 主要宿主机制 |
|---|---|---|---|
| 1 | 语言与基础编辑 | 双语言语法/注释/括号/折叠/片段；JWave/Tcl/XDC/SDC/UCF 辅助语言 | TextMate、language-configuration、snippets |
| 2 | 格式化 | Verilog/SV 全文与整行选区；BOM/EOL/末尾换行保护 | DocumentFormattingProvider、外部 Verible |
| 3 | 语言服务 | Verible 按根懒启动；定义、引用、大纲、补全、hover、rename、诊断；重启 | vscode-languageclient、LSP |
| 4 | 内置导航 | 未打开文件的模块/entity、端口、参数、局部声明；同名歧义；未保存修改；多根隔离 | 自建索引 + Definition/Hover/Completion Provider |
| 5 | 静态工程索引 | `verible.filelist`、`.f` 嵌套、目录扫描、排除规则、截断 | ProjectManager、文件监听、Verible CST |
| 6 | 层级与工程视图 | Project Hierarchy、Project Files、top 选择、引用/歧义/循环/generate 状态 | TreeView、TreeDataProvider |
| 7 | Vivado `.xpr` | 自动解析/绑定、源文件/约束/仿真集、top、include/define、审计、编译数据库、影响分析 | XML 解析、WorkspaceFolder、TreeView |
| 8 | 生成 | 具名例化、复制、插入预览、testbench 骨架、仿真任务、配置迁移预览 | Webview/Untitled、Clipboard、WorkspaceEdit、tasks.json |
| 9 | 波形 JWave | 严格 JSON/schema、诊断/quick fix、底部 Panel/编辑器 Webview、主题、live、SVG/PNG、复制 | WebviewView/WebviewPanel、WaveDrom、canvas |
| 10 | VCD/FST | VCD 摘要、VCD/FST 波形入口、fst2vcd | 外部工具 + Webview |
| 11 | SVA 生成 | 从 JWave 生成可审阅 SVA；采样/复位/边界；导出 | Webview + 纯生成器 |
| 12 | 校验 | 7 后端、按根/按文档、停止、可用性、诊断报告、baseline、新诊断 | DiagnosticCollection、子进程、任务 |
| 13 | 约束 | UCF→XDC 确定性转换、partial/manual 报告、预览、排他保存 | 纯转换 + Untitled + 文件写入 |
| 14 | Vivado Tcl 帮助 | 730 命令/3,886 选项的补全、hover、Help Panel、前进/后退、中英切换 | Completion/Hover Provider、WebviewView |
| 15 | 引脚检查 | Vivado 设备快照、pin table、prepare/run/stop、XLSX/报告、显式保存 | 子进程、文件系统、Webview/输出 |
| 16 | 重构 | 安全 rename 预览、add port 预览 | WorkspaceEdit、自定义 Provider |
| 17 | 工具管理 | 固定工具安装、缓存状态、校验、回退、取消、Doctor、日志 | 下载/解压/哈希/版本探测、OutputChannel |
| 18 | AI 集成 | Copilot Chat 只读 `projectContext` 工具 | vscode.lm.registerTool |
| 19 | 宿主集成 | 62 命令、菜单、快捷键、设置、视图、输出通道、状态、信任/虚拟/远程 | VS Code 扩展宿主全套 |

### 2.3 代码规模与耦合

| 模块 | 行数（约） | `vscode` 直接导入文件数 | 复用判断 |
|---|---:|---:|---|
| `src/project` | 11,213 | 0 / 24 | 高复用：索引、filelist、CST、Vivado 模型（VHDL 部分不迁移） |
| `src/generation` | 2,487 | 0 / 9 | 高复用：例化、testbench、仿真任务、迁移 |
| `src/validation` | 4,155 | 0 / 10 | 高复用：后端适配、计划、报告 |
| `src/pincheck` | 6,665 | 0 / 25 | 高复用：解析、规则、证据、XLSX、Vivado 启动 |
| `src/sva` | 2,682 | 0 / 9 | 高复用：表达式、协议、生成 |
| `src/constraints` | 2,330 | 0 / 7 | 高复用：UCF/XDC 转换 |
| `src/refactor` | 773 | 0 / 2 | 高复用：rename/add-port 规划 |
| `src/tools` | 3,252 | 0 / 6 | 高复用：工具解析/安装/缓存 |
| `src/core` | 618 | 0 / 3 | 高复用：ToolRunner/Resolver |
| `src/waveform` | 11,185 | 4 / 22 | 模型/解析可复用；Host/Webview 需重写 |
| `src/format` | 2,422 | 1 / 6 | 核心可复用；VS Code 适配层重写 |
| `src/navigation` | 1,273 | 1 / 10 | 核心可复用；Provider 层重写 |
| `src/features` | 9,322 | 大量 | 低复用：控制器/视图/命令/Webview 全部重写 |
| 测试 | 30,996 | — | 纯逻辑测试可迁移；Extension Host 测试需重写 |

> 关键结论：**非 UI 核心约 4.5–5 万行基本不依赖 `vscode`**，可以抽成 `zen-verilog-core` 供 Node LSP/CLI 复用。真正昂贵的是 `src/features` 的宿主适配、Webview 和 31k 行测试。

---

## 3. Zed 扩展能力边界

### 3.1 能做

| 能力 | Zed 机制 | 对 one-verilog 的意义 |
|---|---|---|
| 语言/语法/高亮/括号/缩进/outline | `languages/<lang>/config.toml` + `[grammars.*]` + `*.scm` | 双语言基础编辑可原生落地 |
| Snippets | `snippets = ["./snippets/verilog.json", ...]`，VS Code 风格 JSON | 3 组片段可直接迁移 |
| LSP | `[language_servers.*]` + `language_server_command/initialization_options/workspace_configuration` | Verible/slang 可接入；支持多服务器 |
| 格式化 | LSP `documentFormatting/rangeFormatting`，或用户 `languages.<lang>.formatter` 外部命令 | Verible LS 原生支持全文+选区 |
| 语言任务 | `languages/<lang>/tasks.json`（扩展自带）| 可把 CLI 子命令放进 `task::Spawn`，用 `$ZED_FILE` 等变量 |
| 进程/下载/npm | `process::Command`、`download_file`、`npm_install_package` + capabilities | 可下载工具、运行 Node LSP/CLI |
| 自定义 LSP | 扩展声明服务器，命令可为 Node/原生二进制 | 可实现 code action、诊断聚合、range format、Tcl 补全 |
| Slash command | `[slash_commands.*]` + `run_slash_command` | 可在 Agent 面板跑 CLI、输出文本；不是编辑器命令 |
| MCP context server | `[context_servers.*]` + `context_server_command` | 可替代 Copilot LM tool，向 Zed Agent 提供工程上下文 |
| DAP | `[debug_adapters.*]` + `get_dap_binary` 等 | 可选：仿真调试；one-verilog 本身没有 DAP |
| 主题/图标 | themes/icon_themes | 非重点 |

### 3.2 不能做（硬边界）

| 宿主能力 | Zed 现状 | 受影响功能 |
|---|---|---|
| 注册命令面板项 | manifest 无 `commands` 字段，trait 无 `run_command` | 62 个 `hdlToolkit.*` 命令无法 1:1 |
| 编辑器右键菜单/标题栏按钮 | 无贡献点 | Generate/Copy/Insert、UCF 保存等入口 |
| TreeView/自定义项目树 | 无 API | Project Hierarchy、Project Files |
| Webview/Panel/编辑器标签页 | 无 API | Waveform、Vivado Help、预览 |
| 设置 schema/默认值/设置 UI | manifest 无 `configuration`；只能读 `get_settings` | 上游 66 个、zen 范围 54 个 `hdlToolkit.*` 设置无法贡献 |
| 快捷键贡献 | 无 | 只能用户自己写 keymap |
| 状态栏/进度条/输出通道 | 无 | Doctor、安装进度、校验状态、日志 |
| 剪贴板写入 | 无 | Copy Instantiation |
| 直接缓冲区编辑 | 扩展 WASM 无 buffer API | Insert Preview；只能走 LSP WorkspaceEdit |
| 文件写入/目录枚举/文件监听 | `Worktree` 只有 `read_text_file/which/shell_env/root_path` | 工程扫描、生成保存、预览文件；只能交给 CLI/LSP |
| 自定义 DiagnosticCollection | 仅 LSP 诊断 | 7 后端校验结果聚合 |
| 动态任务提供 | 只有语言 `tasks.json` 静态模板 | 按当前工程动态生成任务；需 CLI 写 `.zed/tasks.json` |
| Copilot LM tool 1:1 | 无 `vscode.lm` 等价；用 MCP/Agent | `projectContext` 工具 |

### 3.3 关键替代机制

| VS Code 机制 | Zed 替代 | 等价度 |
|---|---|---|
| 命令面板 | `task::Spawn` 任务模态、code action、slash command | 中/低；无统一入口 |
| TreeView | `outline`（当前文件）、workspace symbols、导出 Markdown/JSON | 低；无项目树 |
| Webview Panel | 外部浏览器/系统查看器 + 导出 SVG/PNG/Markdown | 低；无内嵌、无 live |
| OutputChannel | 任务终端、slash command 输出、Zed 日志 | 中 |
| WorkspaceEdit | LSP `WorkspaceEdit`（code action/rename）| 高（仅 LSP 路径） |
| DiagnosticCollection | LSP `publishDiagnostics` | 高（仅 LSP 路径） |
| 剪贴板 | CLI 调 `pbcopy`/`xclip`/`clip` | 中；平台相关 |
| 文件写入/监听 | Node CLI/LSP 直接 fs + watcher | 高；但不在扩展 WASM 内 |
| 设置贡献 | 用户 `settings.json` + 文档 + `get_settings` 读取 | 低；无 schema/UI |

> 证据与 API 细节见 [zed-capability-boundary.zh-CN.md](zed-capability-boundary.zh-CN.md)。

---

## 4. 逐域可行性矩阵

> “覆盖”指功能结果可达比例；“交互”指与 one-verilog 的操作/反馈等价程度。两者不可混为一谈。

| 功能域 | 覆盖 | 交互 | 结论 | 主要机制 | 估算 |
|---|---:|---:|---|---|---|
| 语言/语法/注释/括号/片段 | 95% | 90% | **A** | language config + grammar + snippets | 1–2 周 |
| LSP 导航/诊断/补全/hover/rename | 85% | 80% | **A/B** | Verible/slang | 2–3 周 |
| Verilog/SV 格式化 | 95% | 75% | **B** | Verible LS 全文 + range formatting | 1–2 周 |
| 工程索引（数据层） | 80% | 40% | **C** | Node CLI/LSP 复用 core | 4–6 周 |
| 工程层级（TreeView） | 60% | 10% | **D** | 无树 API；只能导出/outline | 2–3 周（仅数据） |
| 例化/testbench/仿真任务 | 80% | 50% | **C** | LSP code action + CLI + 语言任务 | 4–6 周 |
| 波形/JWave | 40% | 15% | **D** | 无 Webview；外部浏览器/导出 | 3–4 周 |
| VCD/FST | 50% | 20% | **C/D** | CLI + 外部查看器 | 2–3 周 |
| SVA 生成 | 70% | 45% | **C** | CLI + 导出 | 2–3 周 |
| 校验（7 后端） | 85% | 65% | **C** | 自定义 LSP 聚合 + CLI | 4–6 周 |
| Vivado `.xpr`/审计/编译库 | 80% | 40% | **C** | CLI 解析 + 报告 | 3–4 周 |
| Vivado Tcl 帮助 | 60% | 30% | **C/D** | 自定义 LSP completion/hover；无 Panel | 2–3 周 |
| UCF→XDC | 90% | 55% | **C** | CLI 生成 + 预览文件 | 2 周 |
| 引脚检查 | 65% | 20% | **C** | CLI + Vivado + XLSX | 4–6 周 |
| 安全重构 | 75% | 55% | **C** | 自定义 LSP rename/code action | 3–4 周 |
| 工具安装/Doctor | 80% | 50% | **B/C** | 扩展下载 + CLI | 1–2 周 |
| AI 工程上下文 | 80% | 60% | **B** | MCP context server | 1 周 |
| 宿主集成（命令/菜单/设置/状态） | 5% | 5% | **D** | 无对应 API | n/a |
| 远程/多根/信任 | 85% | 75% | **B** | worktree LSP + Restricted Mode | 2–3 周 |

### 4.1 覆盖度汇总

- **原生/重构（A/B）**：约 6 个域，覆盖日常编辑 80%+ 的使用频率，但只占命令面 15%。
- **伴随实现（C）**：约 11 个域，功能可达但入口降级为 task/slash/code action/外部窗口。
- **不可行（D）**：3 个域（层级树、波形面板、宿主集成），是“1:1”目标的硬阻塞。
- **纯扩展**：只能覆盖语言声明、snippets、LSP 启动、语言任务；无法覆盖任何依赖 UI/文件写入/剪贴板的功能。

---

## 5. 关键功能深挖

### 5.1 编辑、语法、snippets：最稳的一块

- Zed 的 `languages/<lang>/config.toml` 支持 `path_suffixes`、`line_comments`、`brackets`、`tab_size`、`hard_tabs`、`autoclose_before`、`word_characters` 等；one-verilog 的 language-configuration 可以逐项映射。
- 高亮从 TextMate 改为 Tree-sitter queries，不能原样复用 `.tmLanguage.json`；需要为 Verilog/SV 写 `highlights.scm`、`brackets.scm`、`indents.scm`、`outline.scm`。上游 `zed-verilog-extension` 已有可用基线。
- snippets 是 VS Code 风格 JSON，可直接迁移；Zed 只使用第一个 prefix，且只支持 JSON，不支持 VS Code 的 `scope` 字段。需要在发布前做格式校验。
- 结论：**A 类，1–2 周**；主要成本在 Verilog/SV 的 query 调优，不在逻辑。

### 5.2 LSP 与格式化：Verible 是最大杠杆

Zed 可直接把 Verible 作为语言服务器启动；Verible LS 本身声明了：

- `textDocument/formatting`、`textDocument/rangeFormatting`
- `textDocument/definition`、`references`、`documentSymbol`、`documentHighlight`
- `textDocument/codeAction`、`rename`、`diagnostic`（pull 模型）
- 可选 `hover`（受 flag 控制）

因此 **Verilog/SV 的全文/选区格式化不需要自己写 formatter**，直接 `formatter = "language_server"` 即可；这比 one-verilog 自建 Verible 适配层更简单。差异在行为契约：BOM/EOL 保留、空输出拒绝、选区外改动拒绝、超时/取消/版本变化保护，需要在 Zed 侧验证或由自定义 LSP 补。

VHDL 已不在本方案范围，因此只需要保留 Verible 这一条格式化路径。结论：**Verilog/SV 格式化 B**。

### 5.3 工程索引：数据层可复用，树不可复用

one-verilog 的 `src/project` 24 个文件、0 个 `vscode` 直接导入，包含 filelist、`.f` 嵌套、Verible CST、Vivado 模型、层次/影响分析。这些可以抽成 Node 库，由 CLI/LSP 调用；VHDL 模型不迁移。

但 Zed 扩展 WASM 的 `Worktree` 只有 `read_text_file`、`which`、`shell_env`、`root_path`，没有目录枚举、写入、监听。所以：

- **扫描/索引**必须放在 CLI 或自定义 LSP（原生进程）里；
- **Refresh Hierarchy** 没有树可刷新，只能重建索引并输出报告；
- **Project Hierarchy/Project Files** 没有 TreeView，只能导出 Markdown/JSON，或用 Zed 的 outline/workspace symbols 近似。

结论：**数据层 C（可复用），UI 层 D（不可行）**。

### 5.4 生成与插入：code action 是唯一编辑器内路径

one-verilog 的 Generate/Copy/Insert 依赖：命令面板、Quick Pick、Untitled 预览、剪贴板、WorkspaceEdit、目标编辑器版本/选区捕获。Zed 中：

- 命令面板 → task modal / code action / slash command；
- Quick Pick → 无等价；只能 code action 列表、task 参数或 CLI 交互；
- Untitled 预览 → 无 Untitled Webview/自定义编辑器；只能生成临时文件，或直接 code action 应用；
- 剪贴板 → 无 API；CLI 调平台命令；
- WorkspaceEdit → LSP code action/rename 可用；
- 目标版本/选区捕获 → LSP 请求自带 version/range，但需要自己实现契约。

最可行的形态是 **自定义 LSP 的 code action**：用户在声明处触发 “Generate Instantiation”，LSP 读取当前 buffer/project index，返回带 `WorkspaceEdit` 的 action；插入即应用，可 Undo。它没有“预览后插入”的两步流程，但能在编辑器内闭环。Copy 只能走 CLI + 系统剪贴板。

结论：**C 类，且交互等价度只有 50% 左右**。

### 5.5 波形与 SVA：Webview 是硬阻塞

one-verilog 的波形不是“生成一张图”，而是：底部 Panel/编辑器 Webview、活动文档绑定、live 重绘、主题跟随、SVG/PNG 导出、复制图像、SVA 面板联动。Zed 扩展没有 Webview/Panel API，也没有 canvas。

可做的替代：

- CLI 读取 `.jwave`，用 WaveDrom/自建渲染器生成 SVG/PNG；
- 用户在外部浏览器/系统查看器打开；
- live preview 用文件 watcher + 自动重新生成 + 浏览器刷新；
- SVA 生成/导出仍可 CLI 完成；
- 诊断可以用自定义 LSP 发布（严格 JSON/schema/quick fix）。

这能覆盖“看到波形/导出/生成 SVA”，但覆盖不了“Zed 内嵌面板、主题联动、点击复制、面板会话保持”。

结论：**波形预览 D（内嵌）/C（导出）；SVA C**。

### 5.6 校验：一个聚合 LSP 比十个任务更合适

one-verilog 的 10 个校验后端中，VHDL 的 xvhdl/vcom/ghdl 已剔除，zen 范围保留 7 个：verible-syntax、verible-lint、xvlog、vlog、iverilog、verilator、slang。它们本身都是 CLI 形态；其中 Verible/slang 另有 LSP 可用于诊断。Zed 的 Problems 面板只显示 LSP 诊断，任务终端输出不会进入 Problems。

因此两条路：

1. **任务化**：`languages/<lang>/tasks.json` 提供 “Run iverilog” 等任务，输出在终端；用户自己看。实现快，但无 Problems、无跨文件聚合、无 baseline。
2. **自定义 LSP 聚合**：一个 `zen-verilog-lsp` 读取工程编译计划，依次/并发跑后端，把结果 `publishDiagnostics`；支持 code action、报告、baseline。工作量大，但体验接近 one-verilog。

推荐 Tier 2 用任务化，Tier 3 再升级为聚合 LSP。

结论：**C 类；任务化 2–3 周，聚合 LSP 4–6 周**。

### 5.7 Vivado / UCF / 引脚检查：CLI 是主形态

这些功能本质是“解析文件 + 调 Vivado/外部工具 + 生成报告/文件”，不依赖编辑器 UI。Zed 侧只需要：

- 语言任务（`zen-verilog vivado audit`、`zen-verilog ucf2xdc`、`zen-verilog pincheck`）；
- 生成 Markdown/JSON/XDC/XLSX 文件，`zed` 打开；
- 自定义 LSP 仅在需要 hover/completion（Tcl 帮助）或 code action（修复）时介入。

损失的是：自动打开 `.xpr`、把目录加入 workspace、TreeView 节点跳转、Help Panel 的前进/后退/中英切换。

结论：**功能 C，UI D**。

### 5.8 AI 工程上下文：MCP 替代 Copilot LM tool

one-verilog 注册 `vscode.lm` 的只读工具 `one_verilog_project_context`。Zed 没有 `vscode.lm`，但有 MCP context server 和 Agent 工具。

可以把 `zen-verilog-lsp`/CLI 的工程模型封装成 MCP server，暴露 `get_project_context`、`get_hierarchy`、`get_compile_plan` 等只读工具。体验从 “Copilot Chat #projectContext” 变成 “Zed Agent 调用 MCP 工具”，不是 1:1，但功能等价。

结论：**B 类，约 1 周**。

---

## 6. 架构选项

### 6.1 选项对比

| 选项 | 组成 | 能覆盖 | 交互 | 成本 | 维护 | 适用 |
|---|---|---|---:|---|---|---|
| **A 纯扩展** | Rust/WASM + 语言/LSP/snippets/任务 | 编辑核心 | 高 | 低 | 低 | 只做“Zed 原生 HDL 编辑” |
| **B 扩展 + CLI/任务** | A + Node CLI + 语言 tasks.json | 编辑 + 批量工程操作 | 中 | 中 | 中 | 可用的工程工作流 |
| **C 扩展 + 自定义 LSP** | B + Node LSP（code action/诊断/格式化/Tcl） | 编辑 + 工程智能 + 校验 | 中高 | 高 | 高 | 接近 one-verilog 的日常体验 |
| **D 扩展 + 独立应用** | C + 桌面/浏览器 UI（波形、树、帮助） | 可做到 1:1 UI | 高 | 最高 | 最高 | 必须 1:1 时的唯一现实路径 |
| **E 上游 API + 扩展** | 推动 Zed 新增 commands/views/webview/settings API | 理论 1:1 | 高 | 取决于上游 | 中 | 长期、社区贡献路线 |

### 6.2 推荐组合

- **Tier 1**：A（纯扩展）——语言、语法、snippets、Verible、格式化、基础任务。
- **Tier 2**：A + B（CLI/任务）——工程索引、层级导出、例化、testbench、仿真任务、UCF、xpr 审计。
- **Tier 3**：A + B + C（自定义 LSP）——诊断聚合、code action、Tcl 帮助、重构。
- **Tier 4**：D（外部预览器）——波形/SVA/引脚检查的富 UI；或只做导出，接受体验降级。

### 6.3 复用策略

1. 从 one-verilog 抽出 `packages/core`：`project`、`generation`、`validation`、`pincheck`、`sva`、`constraints`、`refactor`、`tools`、`core`；去掉 `vscode` 依赖，保留 Node API。
2. `features` 层不迁移：它是 VS Code 命令/视图/Quick Pick/Webview 的编排层，按 Zed 的 task/LSP/slash 重写。
3. `waveform` 的解析/模型可复用；Host/Webview 重写为 SVG/PNG 导出 + 外部查看器。
4. 用一个 `zen-verilog-lsp` Node 进程同时承载 code action/诊断/range format，用 `node_binary_path` 启动；用 esbuild 打包，避免运行时 npm 安装。**M0 必须先验证扩展工作目录/资源路径是否可定位到打包的 JS；不可靠时改为首次下载到扩展工作目录。**
5. 用 `zen-verilog` CLI 承载批处理；通过 `languages/<lang>/tasks.json` 暴露常用命令。
6. 与 one-verilog 共享 core 版本，避免 fork 两套解析器；VS Code 扩展继续作为上游消费者。

### 6.4 不建议的方案

- **把 62 个命令逐个包装成 task**：任务模态会爆炸，用户找不到；应按“编辑/工程/校验/波形”分组，只暴露 8–12 个高频任务。
- **把整个 one-verilog 塞进一个 Node LSP**：启动慢、职责过多、调试困难；应拆成“原生服务器 + 薄聚合 LSP”。
- **在 WASM 里做文件扫描/写入**：API 不支持，且会绕过 Zed 的信任/能力模型。

---

## 7. 工作量与里程碑

### 7.1 总量

| 阶段 | 内容 | 人周 |
|---|---|---|
| P0 技术验证 | 薄扩展 + Verible + snippets + 1 个语言任务 + Node LSP 启动 | 1–2 |
| P1 编辑核心 | 双语言配置/queries、格式化、LSP 设置映射、基础任务、文档 | 3–4 |
| P2 工程与生成 | 抽 core、CLI、索引、层级导出、例化/testbench/仿真任务、UCF/xpr | 5–7 |
| P3 编辑器深度 | 自定义 LSP：诊断聚合、code action、Tcl 帮助、重构 | 5–7 |
| P4 工作流外围 | 波形/SVA 导出、VCD/FST、引脚检查、Vivado 审计 | 5–7 |
| P5 硬化 | 测试、性能、安全、跨平台、打包、迁移文档 | 4 |
| **合计** | 含 20% 缓冲 | **28–37** |

- **最小可用（P0–P1）**：4–6 人周，覆盖 Verilog/SV 日常编辑 80%+。
- **可用工程版（P0–P2）**：11–16 人周（含缓冲），覆盖命令面约 60–70%。
- **高保真（P0–P5）**：28–37 人周，功能可达 80–90%，交互仍无法 1:1。

### 7.2 建议里程碑

| 里程碑 | 验收标准 | Go/No-Go |
|---|---|---|
| M0 | 在 Zed 1.30.2 打开 `.sv`，Verible LS 提供诊断/定义/格式化；Node LSP 能被启动并返回一个 code action | 不通过则停止，不要投入 Tier 2 |
| M1 | `.v/.sv` 语法、snippets、Verible、全文/选区格式化、5 个语言任务可用 | 用户体验评审：能否替代日常编辑 |
| M2 | CLI 能索引多根工程、生成层级 Markdown、例化/testbench/仿真任务、UCF、xpr 审计 | 是否接受终端/任务入口 |
| M3 | 自定义 LSP 提供诊断聚合、例化 code action、Tcl completion/hover | 是否接受 code action 替代命令面板 |
| M4 | 波形/SVA 导出、VCD/FST、引脚检查、Vivado 审计 | 是否接受外部窗口/CLI |
| M5 | 跨平台、性能、安全、文档、发布 | 是否值得长期维护双栈 |

---

## 8. 风险与缓解

| 风险 | 概率 | 影响 | 缓解 |
|---|---:|---|---|
| Zed 扩展 API 继续演进，今天的边界明天变化 | 高 | 中 | 把结论标注版本；每季度复评；薄扩展隔离 API |
| 无 UI API 导致产品目标无法满足 | 高 | 高 | 先确认是否接受 task/code action/外部窗口；否则转独立应用或上游提案 |
| 自定义 LSP 复杂度/性能 | 中 | 高 | 先做协议 spike；限制索引规模；增量更新；复用 core |
| 行为契约（取消/版本/原子写/多根）缺失 | 高 | 高 | 建立契约测试；LSP version/token；CLI 使用 SHA-256 + exclusive create |
| 31k 行测试无法直接迁移 | 高 | 中 | 纯逻辑测试迁移；LSP/CLI 协议测试；人工验收清单 |
| 多语言服务器重复诊断 | 中 | 中 | 默认只开 Verible 或 slang；文档给出 `language_servers` 配置 |
| Windows 路径/Vivado 差异 | 高 | 中 | 分平台验收；CLI 用 argv 不拼 shell；路径空格/中文测试 |
| 工具下载/供应链 | 中 | 高 | 固定版本 + SHA-256；manifest 精确 capabilities；用户可关 |
| 双栈维护（one-verilog + zen-verilog） | 高 | 高 | 共享 core 包；Zed 只做适配层；CI 双端 |
| 波形/SVA 第三方许可 | 中 | 中 | 核对 WaveDrom 等第三方许可证；随包分发 notices |

---

## 9. 需要先确认的产品决策

1. **目标是“日常编辑替代”还是“1:1 功能对齐”？** 前者 4–6 周可交付；后者在纯扩展内不可达。
2. **是否接受伴随 Node LSP/CLI？** 不接受的话，只剩 Tier 1，且大量命令消失。
3. **是否必须在 Zed 内看到波形面板和工程树？** 如果是，需要上游 API 或独立应用；否则只能导出/外部查看。
4. **目标平台？** macOS/Linux/Windows 的 Verible/Vivado 可用性差异很大。
5. **是否接受“任务模态 + code action”替代命令面板/右键菜单？** 这是 C 类功能的主要入口。
6. **是否接受用户手工配置 `settings.json`（lsp 路径/参数、formatter）？** 扩展不能贡献设置 schema。
7. **是否需要兼容 one-verilog 的设置键/命令 ID？** 兼容会增加映射层；重新设计更干净。
8. **维护预算？** 自定义 LSP + CLI + 双栈测试，至少需要 1 名长期维护者。

---

## 10. 最终建议

1. **先做 1–2 周 M0 spike，不做全量规划。** 验证四件事：Verible 在 Zed 1.30.2 的实际能力、Verible range formatting、`languages/<lang>/tasks.json` 的可用性、Node LSP 的启动/延迟。
2. **M0 通过后，按 Tier 1 → Tier 2 → Tier 3 推进；Tier 4 只在明确接受外部窗口后做。**
3. **不要把“Project Hierarchy TreeView / Waveform Webview / 命令面板”写进第一版验收标准。** 它们不是实现难点，是宿主能力缺口。
4. **如果 1:1 是硬需求，正确路径是：向 Zed 提交扩展 API 提案（commands/views/webview/settings/keybindings），或做独立桌面应用；继续在扩展里堆 workaround 会得到高维护、低体验的混合体。**
5. **如果目标是“Zed 上可用的 HDL 工作台”，推荐组合是：薄扩展 + Verible + Node LSP + CLI + MCP。** 这是功能/成本/维护的最优平衡点。

---

## 附录 A：证据索引

| 结论 | 证据 |
|---|---|
| Zed 扩展可声明字段有限 | `crates/extension/src/extension_manifest.rs`；[extension.toml 文档](https://zed.dev/docs/extensions/languages) |
| 无通用命令/视图/设置贡献 | manifest 无 `commands/views/configuration/keybindings` 字段；trait 无 `run_command` |
| Worktree 只读 | `wit/since_v0.4.0/extension.wit`：`read-text-file/which/shell-env/root-path` |
| 语言任务可由扩展提供 | `crates/extension_host/src/extension_host.rs` 加载 `languages/<lang>/tasks.json`；[Tasks 文档](https://zed.dev/docs/tasks) |
| 自定义 LSP 可用 | `language_server_command`；[Language Extensions](https://zed.dev/docs/extensions/languages) |
| Node 可用 | `node_binary_path` / `npm_install_package`；`wit/since_v0.4.0/nodejs.wit` |
| 进程/下载需 capability | `crates/extension/src/capabilities.rs`；[Capabilities 文档](https://zed.dev/docs/extensions/capabilities) |
| Verible 支持全文/选区格式化 | `verible/verilog/tools/ls/verilog-language-server.cc` |
| Zed 远程在服务端跑 LSP/任务 | `docs/src/remote-development.md` |
| Restricted Mode 阻止 LSP/任务 | `docs/src/worktree-trust.md` |
