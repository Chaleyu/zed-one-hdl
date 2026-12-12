# one-verilog 功能面清单

> 用途：为 zen-verilog 的可行性评估提供“功能面底稿”。数据来自本机 `../one-verilog` 的 `package.json`、`package.nls.json`、`README.md`、`docs/` 与 `src/`。
> 基线版本：one-verilog 0.1.0（2026-12-02）。README 的介绍滞后于 `package.json`/`src`；本清单以 manifest 与源码为准。
> **范围：zen-verilog 只覆盖 Verilog / SystemVerilog。** 本清单已从目标范围剔除 VHDL 行，并在设置/后端统计中扣除 VHDL 专属项；上游 one-verilog 仍保留 VHDL 支持。
> 更新：后续新增 BSV、VHDL、Tcl、XDC 的 grammar 级识别与高亮（仅编辑层，无专用 LSP/片段/格式化）；本清单的工程能力统计未计入这部分。

## 1. 总览

| 维度 | 数据 |
|---|---|
| 命令 | 62 个 manifest 命令（另有内部命令，如 `openProjectLocation`、`jumpToSelected`）|
| 设置 | 54 个配置键（zen 范围；上游 66，含 12 个 VHDL 专属键）|
| 语言 ID | 7 个：Verilog、SystemVerilog、JWave（JSON）、Tcl、XDC、SDC、UCF |
| 视图/面板 | 4 类：Project Hierarchy、Project Files、Waveform、Vivado Help |
| 语言服务 | 1 族：Verible |
| 校验后端 | 7 个（zen 范围；上游 10，含 3 个 VHDL 后端）|
| Snippets | 2 组：Verilog、SystemVerilog |
| 源码 | 62,826 行 TS（上游总量，含 VHDL；本方案不迁移 VHDL 部分）|
| 测试 | 30,996 行（上游总量）|

## 2. 语言与文件类型

| 文件 | VS Code 语言 ID | 行为 |
|---|---|---|
| `.v`、`.vh`、`.vl` | `verilog` | 语法、注释、括号、折叠、片段 |
| `.sv`、`.svh` | `systemverilog` | 同上，另含 SV 结构 |
| `.jwave` | `json` | 严格 WaveJSON/JSON 编辑、schema、诊断、JSON 格式化 |
| `.tcl` | `tcl` | Vivado Tcl 补全/悬停/帮助 |
| `.xdc` | `xdc` | XDC 语法与 Vivado 补全 |
| `.sdc` | `sdc` | SDC 语法与 Vivado 补全 |
| `.ucf` | `ucf` | UCF→XDC 预览与保存 |

说明：JWave 复用 `json` 语言，不单独注册语法；`.jwave` 通过 `contributes.languages` 的扩展名绑定进入 JSON 流程。

## 3. 视图与面板

| 视图 | 类型 | 内容 |
|---|---|---|
| `hdlToolkit.project` | Explorer TreeView | HDL Static Hierarchy；顶层、声明、实例、引用/歧义/循环/generate 状态、源码跳转 |
| `hdlToolkit.projectFiles` | Explorer TreeView | HDL Project Files；按目录显示源文件及来源（扫描/filelist/verible.filelist）|
| `hdlToolkit.waveformView` | 底部 Panel WebviewView | JWave 波形；主题跟随、live、SVG/PNG、复制、SVA 控件 |
| `hdlToolkit.vivadoHelpView` | 底部 Panel WebviewView | Vivado Help；730 命令/3,886 选项、前进/后退、中英切换 |

另有 `WebviewPanel` 形态的 “Open Waveform in Editor Tab”。

## 4. 命令清单（按域）

### 4.1 语言服务与宿主（2）

| 命令 ID | 标题 | 说明 |
|---|---|---|
| `hdlToolkit.restartLanguageServices` | Restart Language Services | 按当前根/语言族重启；异常退出最多自动重启一次 |
| `hdlToolkit.showLog` | Show Log | 打开扩展输出日志 |

### 4.2 校验（7）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.validation.runDocument` | Run Validation for Active Document |
| `hdlToolkit.validation.runAll` | Run Validation for Workspace Roots |
| `hdlToolkit.validation.stop` | Stop Validation |
| `hdlToolkit.validation.availability` | Show Validation Backend Availability |
| `hdlToolkit.validation.showReport` | Show Diagnostics Report |
| `hdlToolkit.validation.createBaseline` | Create Diagnostics Baseline |
| `hdlToolkit.validation.showNewDiagnostics` | Show New Diagnostics |

### 4.3 波形、VCD/FST、SVA（9）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.openWaveformPreview` | Open Waveform Panel |
| `hdlToolkit.openWaveformPreviewInEditor` | Open Waveform in Editor Tab |
| `hdlToolkit.toggleWaveformLivePreview` | Toggle Waveform Live Preview |
| `hdlToolkit.generateSvaFromWaveform` | Generate SVA from Waveform |
| `hdlToolkit.exportSvaFromWaveform` | Export SVA from Waveform |
| `hdlToolkit.createSpiWaveTemplate` | Create SPI Wave Template |
| `hdlToolkit.waveform.showVcd` | Show VCD Summary |
| `hdlToolkit.waveform.openVcdWaveform` | Open VCD as Waveform |
| `hdlToolkit.waveform.openFst` | Open FST via fst2vcd |

### 4.4 工程、层级、测试影响（8）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.refreshHierarchy` | Refresh Static Hierarchy |
| `hdlToolkit.setTop` | Set Hierarchy Top |
| `hdlToolkit.clearTop` | Clear Hierarchy Top |
| `hdlToolkit.initializeProject` | Initialize Project Configuration |
| `hdlToolkit.project.exportHierarchy` | Export HDL Hierarchy Documentation |
| `hdlToolkit.project.showTestImpact` | Show HDL Test Impact |
| `hdlToolkit.project.generateAffectedTestTask` | Generate Affected Test Task |
| `hdlToolkit.project.runAffectedTest` | Run Affected Testbench |

### 4.5 生成、例化、配置迁移（7）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.generateInstantiation` | Generate Instantiation |
| `hdlToolkit.copyInstantiation` | Copy Instantiation |
| `hdlToolkit.insertInstantiationPreview` | Insert Instantiation Preview |
| `hdlToolkit.generateIpInstantiation` | Generate Vivado IP Instantiation |
| `hdlToolkit.generateTestbench` | Generate Testbench |
| `hdlToolkit.generateSimulationTask` | Generate Simulation Task |
| `hdlToolkit.previewConfigurationMigration` | Migrate Configuration Preview |

### 4.6 约束（2）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.convertUcfToXdc` | Convert UCF to XDC Preview |
| `hdlToolkit.saveConvertedXdc` | Save Converted XDC |

### 4.7 Vivado 工程、审计、帮助（13）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.vivado.openProject` | Open Vivado Project |
| `hdlToolkit.vivado.clearProject` | Clear Vivado Project Binding |
| `hdlToolkit.vivado.openProjectFolder` | Open Project Folder |
| `hdlToolkit.vivado.showProjectSummary` | Show Vivado Project Summary |
| `hdlToolkit.vivado.auditProject` | Audit Vivado Project Drift |
| `hdlToolkit.vivado.showCompileDatabase` | Show Vivado Compile Database |
| `hdlToolkit.vivado.showBlockDesigns` | Show Block Design Summary |
| `hdlToolkit.vivado.runLint` | Run Vivado Project Lint |
| `hdlToolkit.vivado.previewRepairTcl` | Preview Vivado Repair Tcl |
| `hdlToolkit.showVivadoHelp` | Show Vivado Help |
| `hdlToolkit.vivadoHelp.goBack` | Vivado Help: Back |
| `hdlToolkit.vivadoHelp.goForward` | Vivado Help: Forward |
| `hdlToolkit.vivadoHelp.toggleLanguage` | Vivado Help: Toggle English / Chinese Source |

### 4.8 引脚检查（6）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.pinCheck.check` | Check Pin Table |
| `hdlToolkit.pinCheck.query` | Query Vivado Device Snapshot |
| `hdlToolkit.pinCheck.prepare` | Preview Pin Implementation Bundle |
| `hdlToolkit.pinCheck.run` | Run Pin Implementation Check |
| `hdlToolkit.pinCheck.savePrepared` | Save Generated Pin Check Bundle |
| `hdlToolkit.pinCheck.stop` | Stop Pin Check |

### 4.9 重构（2）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.refactor.previewRename` | Preview Safe HDL Rename |
| `hdlToolkit.refactor.previewAddPort` | Preview Add HDL Port |

### 4.10 工具管理（5）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.installTools` | Install Fixed Tools |
| `hdlToolkit.toolStatus` | Show Tool Cache Status |
| `hdlToolkit.verifyTools` | Verify Cached Tool |
| `hdlToolkit.rollbackTool` | Roll Back Cached Tool |
| `hdlToolkit.cancelToolOperation` | Cancel Tool Operation |

### 4.11 诊断/Doctor（1）

| 命令 ID | 标题 |
|---|---|
| `hdlToolkit.doctor` | Doctor |

> 合计：2+7+9+8+7+2+13+6+2+5+1 = **62**。

## 5. 设置面（54 项，zen 范围）

| 组 | 数量 | 键/说明 |
|---|---:|---|
| Verible/通用语言服务 | 5 | `verible.path`、`formatArgs`、`serverArgs`、`languageServices.enabled`、`tools.timeoutMs` |
| 工程发现 | 1 | `project.exclude` |
| Vivado 工程/帮助 | 5 | `vivado.autoOpenProject`、`enabled`、`language`、`version`、`help.autoOpen` |
| 波形 | 2 | `waveform.livePreviewDelayMs`、`waveform.skin` |
| SVA | 10 | 采样 clock/edge/period/phase、reset enabled/signal/active、moduleName、flexibleBounds min/max |
| 校验 | 23 | `validation.verible.enabled` + 7 后端 × (enabled/path/args) + `slang.autoEnable` |
| 仿真任务 | 1 | `generation.simulationToolchain` |
| 仿真工具路径 | 5 | `simulation.iverilogPath`、`vvpPath`、`xvlogPath`、`xelabPath`、`xsimPath` |
| 引脚检查 | 2 | `pinCheck.vivadoPath`、`pinCheck.timeoutSeconds` |
| **合计** | **54** | |

## 6. 校验后端（7，zen 范围）

| 后端 | 语言 | 形态 |
|---|---|---|
| `verible-syntax` | Verilog/SV | CLI |
| `verible-lint` | Verilog/SV | CLI |
| `xvlog` | Verilog/SV | Vivado CLI |
| `vlog` | Verilog/SV | Questa/ModelSim CLI |
| `iverilog` | Verilog/SV | CLI |
| `verilator` | Verilog/SV | CLI |
| `slang` | Verilog/SV | CLI |

## 7. 能力域与代码量

| 域 | 代码量（约） | 关键实现 |
|---|---:|---|
| 工程索引/模型 | 11,213 | `ProjectManager`、`StaticProjectIndex`、`VeribleCst`、`VivadoProject`（VHDL 部分不迁移）|
| 生成 | 2,487 | `Instantiation`、`Testbench`、`SimulationTask`、`MigrationPreview` |
| 波形 | 11,185 | `Parser`、`VcdParser`、`FstParser`、`WaveformPanel`、Webview |
| 校验 | 4,155 | `backends`、`manager`、`DiagnosticsReport` |
| 引脚检查 | 6,665 | `parser`、`rules`、`evidence`、`host/VivadoLauncher`、`xlsx` |
| SVA | 2,682 | `expression`、`protocol`、`generator` |
| 约束 | 2,330 | UCF parser、XDC index、converter |
| 重构 | 773 | `RenamePlanner`、`AddPortPlanner` |
| 工具 | 3,252 | `ToolResolver`、`ToolRunner`、`archive`、安装/验证 |
| 格式化 | 2,422 | `FormatCoordinator`、`VeribleFormatter`（VHDL formatter 不迁移）|
| 导航 | 1,273 | `NavigationIndex`、`VerilogSource`（VHDL scopes 不迁移）|
| VS Code 适配层 | 9,322 | `features/*Controller`、TreeView、Webview、命令、Quick Pick |

## 8. 与 VS Code 宿主的耦合

`src/` 中直接出现的 VS Code API 根命名空间（按引用次数）：

| API | 次数（约） | 用途 |
|---|---:|---|
| `vscode.Uri` | 235 | 文档/路径 |
| `vscode.TextDocument` | 94 | 缓冲区/版本 |
| `vscode.window` | 252 | 消息、Quick Pick、输入框、编辑器、Webview |
| `vscode.workspace` | 169 | 根、配置、文件监听、WorkspaceEdit |
| `vscode.commands` | 77 | 62 命令注册/执行 |
| `vscode.languages` | 14 | Provider、诊断、格式化 |
| `vscode.tasks` | 2 | 任务模板 |
| `vscode.lm` | 4 | Copilot LM tool |
| `vscode.Webview*` | 11 | 波形/帮助面板 |
| `vscode.TreeView/TreeItem` | 10 | 工程树 |

完整清单见 `src/` 的 `grep` 结果；这里只列影响架构决策的部分。

## 9. 其他宿主集成面

| 项 | 内容 |
|---|---|
| `activationEvents` | 60+：`workspaceContains:**/*.xpr`、`onView:*`、`onLanguage:*`、`onCommand:*`、`onLanguageModelTool:*` |
| `menus` | `editor/context`、`editor/title`、`view/title` |
| `keybindings` | 1 个：F7 跳转到树节点对应源码 |
| `languageModelTools` | `one_verilog_project_context`（Copilot Chat 只读上下文）|
| `viewsContainers` | Waveform、Vivado Help 两个底部 Panel 容器 |
| `jsonValidation` | `.jwave` → `resources/schemas/jwave.schema.json` |
| `capabilities` | `untrustedWorkspaces`、`virtualWorkspaces` 声明 |
| `extensionKind` | `workspace`（远程宿主执行） |
| `taskDefinitions` | 未声明；任务由生成器写入 `.vscode/tasks.json` |

## 10. 行为契约（容易被低估）

one-verilog 的功能不只是“能生成”，还包括：

- **原子性**：生成文件用 exclusive-create；取消/失败不写；已有目标不替换。
- **版本检查**：格式化、插入、保存前检查文档版本、选区、源文件内容哈希。
- **取消/超时**：同一文档新请求取消旧请求；外部工具超时；并发 gate。
- **多根隔离**：每个 workspace root 独立索引、LSP、顶层选择、诊断。
- **受限工作区**：不执行外部工具/语言服务器；只保留安全编辑。
- **虚拟文档**：`git`/`vscode-vfs` 不启动原生进程。
- **安全**：argv 不经过 shell；Verible flag 白名单；禁止 `--inplace`/`--lines`；压缩包 SHA-256/路径穿越防护。
- **可撤销**：插入是单次 WorkspaceEdit；不自动保存。

这些契约在 Zed 侧都需要重新实现/验收，不能只用“命令能跑”衡量。
