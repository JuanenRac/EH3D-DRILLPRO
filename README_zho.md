<!-- =============================================================================
EH3D-DRILLPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-DRILLPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DRILLPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### 用 Rust 跨平台重新实现 Bungard CCD 机器经典 DOS 软件的钻孔流程，提供类似原版的文本模式界面，支持八种语言

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**诚实性核对 - 今天真正能运行的内容：** 一个带 80x25 文本模式界面的 Rust 程序，读取 Excellon `.NCD` 钻孔文件、刀具表和机器配置，对孔排序并显示，然后**在模拟器上**（默认）运行整个作业；若机器文件指定，则通过电脑串口、USB 串口适配器或 EH3D-NODE-BUNGARD **在真实机器上**运行。电脑上运行 637 项测试。在一台真实的 Bungard CCD MTC 上，已经试过三轴回参考点（Z、X、Y 到各自限位开关，并现场确认控制单元的“三轴全部到位”信号）以及每个轴的运动；**也在该机器上运行过一个完整的钻孔作业**。主轴、吸尘器、换刀、每毫米步数（只与原版配置核对过）以及其他任何内容，都不宣称已经测试过。 默认显示 MS-DOS 程序的经典界面，已逐个单元格与原版核对；`--modern` 启动菜单式界面。 可用键盘和鼠标操作，窗口可最大化（画面从 640x400 缩放到 1080p 及更大），配置文件和刀具表可在对话框中编辑并保存，“关于”按钮列出 Bungard CCD 和 CCD/2 机型（支持 MTC 和 ATC）。 控制台版本（`drillpro-console`）在终端中显示同样的界面，支持键盘和鼠标，不需要窗口系统（SSH、文本控制台、旧电脑）。 每个版本的软件包都带有逐行解释的基本配置，以及从一个孔到两万个孔的 `examples` 文件夹。ATC 机型（自动换刀）的换刀功能依据原程序的录制数据实现，尚未在真实机器上运行。

---

> **安全（safety）与信息安全现状：** 本程序不是安全系统。使用真实连接（机器文件中的 `connection`）时，**“开始”会让机器动起来**：先取下刀具，一只手放在机器电源开关上，并随时准备按 `Esc`，它会立即停止作业并关闭步进驱动器。限位开关由机器自己的控制单元监视（它会在开关处自行停住轴）；本软件没有自己的紧急停止，错误的步进字节或速度可能使刀具撞向工件或工作台，或使电机失步。协议层在被解锁之前拒绝移动任何东西，而程序一连接就会解锁它：机器文件中的真实连接就是操作者声明机器已准备好。协议的依据是在模拟器中运行原始程序所录下的记录（golden 测试），在真实机器上，只有回参考点、每个轴的运动和一个完整的钻孔作业宣称试过。本项目是独立的：它不是 Bungard Elektronik 制造、认可或支持的，产品名称只是用来说明它面向哪些文件格式和机器。

## 📋 速览

| | |
|---|---|
| 版本 | `0.3.8` |
| 成熟度 | 脚手架 |
| 测试 | 637 |
| 技术栈 | Rust |
| 真实硬件 | 是，在 Bungard CCD MTC 上：回参考点、每个轴的运动和一个完整作业。主轴、吸尘器、换刀和每毫米步数不宣称已测试。没有机器文件时在模拟器上运行 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 软件 | 🟡 | 带 80x25 文本界面的 Rust 程序读取钻孔文件、刀具表和机器文件，排列孔的顺序，并在模拟器上运行整个作业；机器文件指定时则在真实机器上运行。 |
| 测试 | 🟡 | 637 项测试通过（`cargo test --workspace`）：各种格式、作业规划、模拟器上的协议以及八种语言的界面。 |
| 文件读取器 | 🟡 | 可读取钻孔文件 `.NCD`、刀具表 `DRILLPRO.DTD` 和机器文件 `DRILLPRO.DCF`；只用为测试编写的小型样例文件验证过，没有用过真实电路板的文件。 |
| 机器协议 | 🟠 | 控制单元的字节协议是通过逆向工程重建的，`docs/PROTOCOL.md` 中仍有属于假设的部分；协议层在上膛之前拒绝移动任何东西。 |
| 界面 | 🟡 | 文本界面、菜单、文件对话框和孔的矢量视图支持全部八种语言（已测试）；中文和日文需要系统中有 CJK 字体。 |
| 真实硬件 | 🟠 | 在一台 Bungard CCD MTC 上运行过三个轴的参考点回零、每个轴的移动和一个完整的钻孔作业。主轴、吸尘器、换刀、每毫米步数（只与原版配置核对过）以及其他任何内容都不宣称已测试。 |
| 使用安全 | 🟡 | 按 `Esc` 可在极短时间内停止作业并关闭步进驱动器，限位开关由机器自己的控制单元监视；软件本身没有急停。 |
| 服务器连接 | 🟠 | 设置 `connection = server` 后，程序把作业发给 EH3D-SERVER 并跟踪进度；这条路径只在模拟器上跑过。 |
| 现成安装包 | 🟡 | 首个发布版本带有 Windows、Linux 和 macOS（Apple 芯片与 Intel）的安装包，各附 SHA-256，由发布工作流构建。 |
| 文档 | 🟡 | 八种语言的 README、标明仍属假设之处的协议说明，以及列出每个调校值的机器文件指南。 |

## 🎯 概述

* **文件读取器**：Excellon `.NCD` 钻孔文件（带或不带 `M48` 文件头，模态坐标，1 mil 英制单位）、刀具表 `DRILLPRO.DTD` 和机器配置 `DRILLPRO.DCF`。
* **作业规划器**：对孔排序（按文件顺序、先 X、先 Y 或最短路径），并按刀具保持分组。
* **界面**：80x25 的文本模式屏幕，带有 CGA 颜色、菜单、文件对话框和孔的矢量视图，显示在一个窗口中。支持英语、西班牙语、意大利语、德语、法语、葡萄牙语、中文和日语：可在菜单中选择语言，或用 `--lang` 启动。
* **机器协议**（`protocol/`，crate `eh3d-drillpro-protocol`）：一个没有界面的库：字节传输（串口或模拟器）、带加减速曲线的毫米级运动规划，以及在解除保险之前拒绝运动的安全闸。
* **模拟器**：整个作业无需硬件即可运行到结束；测试使用它。
* **机器**：控制单元通过串口连接、使用过 DOS 软件 4.6 的机器：Bungard CCD MTC 和 CCD/2 MTC（手动换刀；CCD/2 台面较小，325 x 270 mm）。台面尺寸等机器常数来自机器的配置文件。只在一台 CCD MTC 上试过，主轴（钻头）和吸尘器启动输出尚未试过。两种 ATC 型号（CCD ATC 和 CCD/2 ATC，自动换刀）也已涵盖，通过机器文件中的换刀器刀架；换刀依据原程序的录制数据，尚未在真实机器上运行。XL 型号及之后的机器带有自己的现代控制单元和软件，不在支持范围内。
* **机器文件**（`machine.cfg`，DRILLPRO 与 ROUTEPRO 共用）：作业如何到达机器（`demo` 模拟器，`rs232` 电脑自己的串口，`usb` USB 串口适配器，`node` 经网络的 EH3D-NODE-BUNGARD），并且每行一个值，记录在真实机器上调出的所有参数：搜索速度和加减速斜坡、校准跳、电机极限。 其中两个值：`server_max_answer_mib`（默认 8，范围 1 到 256）是程序从服务器一次应答中读取的最大量，`level_max_lift_mm`（默认 2，范围 0.1 到 20）是高度图校正在路径上任一点能抬高或降低 Z 的最大量；要求更多的图会被拒绝。从本机直接在机器上运行的作业，会在开始和结束时记录到数据文件夹的 `eh3d-jobs.log` 中（`job_log`，默认开启）。
* 作业可以暂停：在当前孔或路径完成、机头离开电路板后停住（菜单界面按 `P`，经典界面按 `Esc`，按 `Cont.` 继续）；设置 `pause_spindle = stop` 时主轴也会停止，机头移动前会再次确认。EH3D-SERVER 上的作业无法在此暂停；停止功能照旧随时可用。
* **回参考点**：Z 先上升到限位开关，然后 X 和 Y，最后做一次柔和的校准跳。控制单元在 RI 线上报告“三轴全部到位”，程序监视这条线；机器已停在原点时，它跳过搜索，先让 X 和 Y 离开开关 10 mm，再重新搜索，从而现场看到它们到位。
* **平稳运动**：运动以一条连续数据流发出，字节位置携带时间（否则 USB 适配器会成批地交付字节），Z 逐字节运动，`Esc` 在一瞬间取消作业并关闭步进驱动器。
* **没有机器的纸上计划**（`drillpro-plan FILE.NCD [--data DIR] [--lang CODE]`）：用与开始作业相同的孔、刀具、刀库和机器文件算出作业会做什么，并打印孔、刀具、计划步骤、被排除的孔、每个轴走到哪里、时间、作业检查以及与行程比较的结论。不连接也不发送任何东西。示例文件的计划保存在 `tests/golden/`，由测试比较，因此任何改变步骤、时间或检查的修改都会被发现。
* **纸上计划中的表单选项，以及被重复钻的孔：** `drillpro-plan` 还接受 `--sort none|x|y|special`、`--from N` 和 `--to N`（文件中的矢量，从1开始计数）、`--skip-tool T`（可多次给出）、`--skip-duplicates`、`--per-tool`（每把刀具一行，给出其孔数和钻头行程）以及 `--check`（计划超出机器行程时退出码为1）。若文件把同一位置的孔用同一刀具钻两次，载入时会说明有多少个；`--skip-duplicates`（作业选项 `skip_duplicates`，默认关闭）会省去重复的孔，计划会对其计数（`repeats left out`）。
* **套件项目（`.eh3d`）**（`src/eh3dfile.rs`）：`drillpro-plan project info FILE.eh3d` 显示作业（分支 `manufacturing/`，即 `.eh3dproj` 包）的图层以及项目中保存的计划，计划过期时以代码 1 结束；`drillpro-plan project plan FILE.eh3d [--layer NAME]` 为作业的每个钻孔层（或指定的那一层）制定计划，并附上该层的副本和来源分支的内容，只保存到分支 `drillpro/`。窗口和终端版打开 `.eh3d` 文件时，如果作业有多个钻孔层，会询问打开哪一层，而不是直接取第一层（命令行中可用 `--layer NAME` 指定，含多个钻孔文件的 ZIP 压缩包也适用）；屏幕显示当前打开的是第几层（共几层）以及哪些层本次不钻，在真实机器上的作业结束时也会提示，还会说明计划是否过期，按 `Ctrl+S` 保存该层的计划。不生成任何机器文件。仅用虚构文件做过无屏幕测试，尚无人试用。当保存计划会移除项目或其分支的签名时，界面会先询问（`Enter` 的回答是“否”），不同意则什么也不写。打开或在此写入之后又被其他程序保存过的项目不会被覆盖，即使是在等待确认期间保存的也一样：界面以八种语言说明情况，并可选择重新读取、将计划保存到另一名称的副本或关闭；`drillpro-plan project plan` 同样会拒绝。
* **退出码**（`src/bin/drillpro_plan.rs`）：`drillpro-plan` 运行顺利时以 `0` 结束；检查未通过（`--check` 时计划超出行程、项目中的计划已过期）或工作无法完成（文件不存在或无法读取）时以 `1` 结束；命令行用法错误（不存在的选项或命令、缺少值或值无效）时以 `2` 结束。哪项检查失败写在消息里，而不是写在代码里。`--machines` 和 `--server-status` 遵循同样的代码：机器文件无法读取或服务器没有回应时为 `1`，机器文件中没有可询问的服务器时为 `2`。
* **主轴**：默认使用控制单元自己的（锁存位，最高 60000 rpm）；在机器文件中设置 `spindle = node` 后，作业改为向 EH3D-NODE-BUNGARD 要求主轴（节点输出端的变频器，节点最大值以内的任意转速，任何停止时都会停转）。使用节点时，程序还会读取机器的指示灯，因此每个轴到达原点都能实时看到，无需在数据流中间读取原点线。
* **服务器连接**（机器文件中的 `connection = server`，配合 `server_address`、`server_token` 和 `server_machine`）：程序不再自己驱动机器，而是把作业发给 [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)，由它按机器的常数规划、通过机器的节点执行，并告诉程序进展如何；程序照常显示进度并回答对话框，`Esc` 会停止服务器上的作业，关闭程序则不会停止它。
* **服务器为运行画面增加的内容：** 服务器上的作业会在进度下方显示服务器已限制的主轴超限项（机器的主轴开关为 `warn` 时；为 `reject` 时服务器会拒绝作业并说明原因），如果机器带有钻头节点，还会显示主轴转速和温度。
* **作业压缩包、Offset 窗口和模拟**：作业可以打包成 ZIP 压缩包（Select File 窗口可进入其中，`drillpro JOB.ZIP` 会载入其中第一个钻孔文件）；文件名旁的箭头列出 `*.NCD`、`*.ZIP` 和 `*.*` 模式；刀具窗口和配置窗口的 Load 按钮用于选择要载入的文件；在真实机器上，Offset 窗口会让机器回零、跟随窗口的每一次移动并再次回零；模拟作业所用的时间与机器实际所需相同。
* **提示音**：机器文件中的 `sound_finish` 和 `sound_tool_change` 分别可以是 off（默认）、`default`（程序自带的音调）或你自己的 WAV 文件路径；前者在作业自行结束时响起，后者在机器要求换刀时响起。 `sound_check_ok` 和 `sound_check_bad` 对使用钻头摄像头进行的电路板目视检查起同样作用（默认关闭；语音会说明检查合格或不合格）。
* **多台机器和工位**：当 `connection = server` 时，`drillpro --machines` 列出服务器的所有机器，按工位分组，显示每台的状态、作业和就绪作业（服务器一次回答所有机器），`drillpro --machine ID` 把本程序的作业发给该机器，而不是机器文件中的那台；各机器同时运行，每台一个作业。
* **与服务器的连接就是套件统一的连接：** 程序通过 EH3D-COMMON 的 `eh3d-serverclient`（所有机器程序共用的客户端）与 EH3D 服务器通信。每个请求都有时间限制，并以递增的间隔重试；创建作业的请求绝不会发送两次；服务器的拒绝会按其代码以系统语言说明。机器文件除 `server_address`、`server_token`、`server_machine` 和 `server_max_answer_mib` 外，还接受 `server_timeout_s`（1 到 120，默认 15）、`server_retries`（0 到 5，默认 2）和 `server_mdns`（默认 `off`）。`drillpro --server-status` 询问服务器的状态并打印连接的指标（请求数、重试、延迟）。写作 `https://` 的服务器只凭 `server_tls_pin` 中保存的证书使用。
* **在“配置”窗口中选择连接：** 下拉列表列出作业到达机器的五种方式（模拟器、串口、USB 适配器、EH3D 节点和 EH3D 服务器），下方显示每种方式所需的内容：端口、地址和令牌、服务器上的机器；所选内容会经过检查，用“确定”应用，并写入机器文件而不改动其其他行。
* **闪烁的光标：** 正在编辑的数字或文本字段的光标会闪烁（亮半秒、灭半秒），与其所遵循的界面一致。
* **带连接点的拼板与可继续的作业：** 拼板外侧可留连接点（几个、多宽、在哪里），作业可跳过已完成的孔，停止后能继续；窗口以最大化打开。
* **不平的工作台、语音提示和钻头节点：** 作业选项可以带上工作台高度图，无论工作台高低，每个孔在板上的钻深都相同（没有高度图则不变）；作业结束和请求刀具的声音可以是语音（`sound_finish = voice:es:f`），取自程序旁的 `voices` 文件夹；机器文件可以写明钻头节点（`head_node`、`head_address`、`head_token`、`head_certificate`、`head_camera`），供现代界面使用。
* **节点令牌从不传输：** 使用 `connection = node` 时，程序用 `node_token` 的 HMAC 证明回应节点的质询，并用会话密钥和计数器封印之后的每条指令，监听网络的人既读不到令牌，也无法重发指令。固件尚不要求证明的节点会被拒绝，除非机器文件写有 `node_plain_token = on`（默认关闭；此时令牌以明文发送）。
* **启动前的摘要和空跑：** 作业移动真实机器之前，先在纸面上按控制器读取步进的方式跟随精确的计划，并用一个窗口显示作业的内容、所需时间、各轴行程范围，以及文件中可疑之处（作业极小或远离角落、大于工作台，或被不等于 1 的比例拉伸）；只有接受后作业才会开始。会使某个轴超出行程的计划会被拒绝（`dry_run = reject`，默认），或仅给出警告（`warn`）。由机器文件中的 `confirm_start`、`dry_run_margin_mm`、`sanity_tiny_mm` 和 `sanity_far_mm` 设置。测量和摘要来自 EH3D-COMMON 中的 `eh3d-summary`，因此每个程序给出的说法都一样。
* **按时间计算的进度与剩余时间：** 作业窗口按步进在机器上所需的时间显示已完成的部分（回参考点、长距离移动和等待按其耗时计算，并非所有动作都等同于一个孔），并显示剩余时间；已完成的孔数来自计划本身携带的标记。

### 🆚 原版与本版本

原版是 Bungard 控制 CCD 机器的闭源 MS-DOS 程序。本版本根据对原版行为的录制（它的屏幕、文件以及发送给控制单元的内容）重新编写，不含原版的任何代码。相同之处与不同之处如下：

| 方面 | 原版 (MS-DOS) | 本版本 |
|---|---|---|
| 电脑 | 只能是 MS-DOS 电脑（或模拟器） | Windows、Linux 和 macOS，32 位和 64 位；另有用于 SSH 和旧电脑的控制台版本 |
| 界面 | 80x25 文本模式 | 默认是同样的经典界面，已与原版逐格核对，支持鼠标，窗口可从 640x400 缩放到 1080p 及更大；`--modern` 提供菜单式界面，EH3D-BUNGARD-GUI 提供图形界面 |
| 语言 | 程序自带的语言 | 八种：英语、西班牙语、意大利语、德语、法语、葡萄牙语、中文和日语，可从菜单或用 `--lang` 切换 |
| 拼板 | 在工作台上复制板子 | 在工作台上复制板子；中途中断的作业可从下一个孔继续 |
| 与机器的连接 | 电脑串口连接控制单元 | 默认是模拟器；真机上可用串口、USB 串口适配器、通过网络的 EH3D-NODE-BUNGARD 或 EH3D-SERVER，在 Config 窗口的下拉列表中选择 |
| 新增 | 以上都没有 | 可运行整个作业的模拟器、作业结束和请求刀具的提示音、通过服务器同时管理多台机器、ZIP 作业压缩包、DXF 和 Gerber 轮廓、闪烁光标，以及每次改动都会运行的测试集 |
| 源码与许可 | 闭源、专有 | 开源（GPL-3.0-or-later），用 Rust 编写 |
| 成熟度 | 在真实机器上使用多年 | 年轻得多：在一台 Bungard CCD MTC 上运行过参考回零、各轴运动和一个完整的钻孔作业；主轴、吸尘器、换刀和每毫米步数不宣称已测试 |
* **八种语言：** 文本界面、菜单和对话框支持英语、西班牙语、意大利语、德语、法语、葡萄牙语（葡萄牙）、中文和日语，程序自己写出的故障信息也一样（系统或连接给出的细节按原样显示）。写着 `pt-br` 或 `fr-ca` 的设置文件按葡萄牙语或法语读取；写着程序以前有、现在没有的语言时以英语启动。

## 🧩 在 EH3D 中的角色

EH3D-DRILLPRO 是 EH3D 家族中的独立程序，面向其控制单元需要由 PC 生成每一个电机步进的机器。它的铣削姊妹项目 EH3D-ROUTEPRO 复用其协议、屏幕和语言支持。对于打包成 ZIP 压缩包的作业，它使用 EH3D-COMMON 的一个 crate（`eh3d-archive`），编译时必须放在它旁边；以后可以用 EH3D-CORE-LIBS 的 Excellon 读取器替换自己的读取器。 机器的文件（钻孔文件、HP-GL 文件、刀具表和机器配置）来自 EH3D-COMMON 的 crate `eh3d-bungard-formats`，它同样必须放在旁边。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DRILLPRO 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>

本仓库各部分如何协作：谁在使用它、它包含什么、它依赖什么。图片由 `docs/architecture.json` 绘制，并与代码核对。

## 🖼️ 屏幕截图

<p align="center">
  <img src="images/screens/drillpro-01-main.png" alt="经典程序的主屏幕" width="80%">
</p>

<p align="center"><em>经典程序的主界面，与机器自带程序的画法一致：比例、偏移和裁剪、作业的矢量以及按钮。</em></p>

<p align="center">
  <img src="images/screens/drillpro-02-tools.png" alt="刀具数据窗口" width="80%">
</p>

<p align="center"><em>刀具数据：换刀器每个位置的附加行程、进给和主轴转速，以及每把刀具的使用量。</em></p>

<p align="center">
  <img src="images/screens/drillpro-03-config.png" alt="机器参数窗口" width="80%">
</p>

<p align="center"><em>机器参数：文件的坐标、孔的排序、速度、加减速、修正和语言。</em></p>

<p align="center">
  <img src="images/screens/drillpro-04-connection.png" alt="与机器的连接，以及连接方式的列表" width="80%">
</p>

<p align="center"><em>与机器的连接：在下拉列表中选择的方式及其所需内容（此处为 EH3D 服务器）。</em></p>

## 🚀 快速开始

需要稳定版的 Rust 工具链。

```bash
cargo build --release --features gui
cargo test --workspace --features gui,console
cargo clippy --workspace --all-targets --features gui,console -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

用 `run.bat`（Windows）或 `./run.sh`（Linux 和 macOS）运行；两者都会在需要时先构建程序：`run.bat [文件.NCD] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`。`--data` 是存放 `DRILLPRO.DTD` 和 `DRILLPRO.DCF` 的文件夹（默认：`testdata/`），`--dump` 将屏幕以纯文本输出。按键：`Alt` 加高亮字母打开菜单，方向键移动，`Enter` 确认，`Esc` 返回；也可以点击菜单栏。中文和日文需要系统字体中有 CJK 字体。 `--connection FILE` 指向不同于默认的机器文件（Windows 上默认为 `%APPDATA%\EH3D\machine.cfg`，其他系统为 `~/.config/eh3d/machine.cfg`）；没有机器文件时程序在模拟器上运行。 `--modern` 启动菜单式界面，而不是经典界面。未声明数值书写方式的钻孔文件（没有文件头的机器文件、只有 `INCH`）会被拒绝，直到选择格式：`--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz`，保存在数据文件夹的 `DRILLPRO.FMT` 中（`ask` 取消选择）。界面也会询问：此类文件被拒绝时，会弹出窗口列出各种格式并保存所选项（仅按回车不会选择任何格式）；之后可在参数窗口中更改（`--modern` 下在配置界面按 `F`）。

## 🧪 测试

测试套件共有 637 个测试（`cargo test --workspace`）。它们检查文件格式（钻孔文件、刀具表和机器文件，以及写回）、作业规划、模拟器上的协议（字节、运动、回参考点、锁存位、与节点的连接，以及未启用前拒绝运动的安全门）、逐个字符单元核对的经典界面，以及八种语言的界面。CI 还会运行 `cargo fmt --check` 和把警告当作错误的 `cargo clippy`，并由 `python -I tools/ci_validate.py` 检查清单、版本、变更日志和八个 README。故障模拟（`eh3d_drillpro_protocol::faulty`）包裹模拟器并故意让连接出错：不应答的单元、卡在高电平的故障线、永不闭合的限位开关、运行中途被拔掉的电缆、无法读取的状态，以及按固定种子丢失的字节；测试检查提示信息、停机和恢复。它没有在真实机器上运行过。

程序接上机器当天的自检：`python tools/machine_selftest.py` 读取机器文件（`DRILLPRO.DCF`）和刀具表，并按模型检查（速度与串行线路的关系、加速度、主轴启动时间、刀具转速、深度）；`--measure` 引导用秒表测量，并把建议的机器文件写成新文件，绝不覆盖你的文件。它不会向机器发送任何东西。其测试在 CI 中运行（`python -I -m unittest discover -s tools -p "test_*.py"`）。手动步骤见 [docs/HARDWARE_CHECKLIST.md](docs/HARDWARE_CHECKLIST.md)。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json` 中，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。发布版本在 GitHub 上公开。

**预编译软件包：** 每个发布版本都附带适用于 Windows（zip）、Linux（tar.gz）和 macOS（Apple 芯片与 Intel，tar.gz）的软件包，内含程序、许可证和本 README，旁边附有各自的 SHA-256。它们由本仓库的 `Release binaries` 工作流构建。请从 Releases 页面下载；在 Linux 上，窗口需要 X11 或 Wayland。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-DRILLPRO 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-DRILLPRO/
├── src/
│   ├── classic/                                 MS-DOS 程序的经典界面、对话框和按键
│   ├── job.rs runner.rs                         排列孔位，并在独立线程中运行作业
│   ├── app.rs screen.rs textapp.rs              80x25 文本屏幕和现代菜单
│   ├── eh3dfile.rs                              .eh3d 项目：读入作业，存入计划
│   ├── i18n.rs texts.rs                         八种语言及其文本
│   ├── gui.rs console.rs bin/                   窗口、终端版本和可执行文件
│   ├── server_link.rs cli.rs                    与 EH3D-SERVER 的连接和命令行
│   ├── lib.rs                                   库的入口
│   ├── crash.rs runlog.rs                       崩溃和已运行作业的记录
│   ├── drill_format.rs                          未声明格式的钻孔文件的格式
│   ├── input_guard.rs                           读取文件的限制
│   ├── dryrun.rs summary.rs                     空运行和作业前摘要
│   ├── hold.rs progress.rs                      作业的暂停和进度
│   └── server_wire.rs work_contract.rs          对服务器的请求及其约定
├── protocol/src/
│   ├── safety.rs                                未启用前拒绝运动的保护门
│   ├── motion.rs positioner.rs                  带加减速的毫米级运动
│   ├── execute.rs job.rs                        把作业转换成字节流
│   ├── homing.rs latches.rs faulty.rs           回参考点、锁存位和故意出错的连接
│   ├── serial.rs node.rs nullmodem.rs           串口、节点和模拟器
│   ├── connection.rs tuning.rs                  机器文件及其调校值
│   ├── lib.rs                                   协议 crate 的入口
│   ├── link_auth.rs                             对节点质询的应答
│   └── sound.rs                                 作业提示音：结束和换刀
├── tests/                                       格式、作业规划、经典界面和所有语言的界面
├── docs/                                        协议说明、经典界面、连接指南和含全部取值的机器文件
├── testdata/                                    为测试编写的小型示例文件
├── config/                                      逐行解释的基本配置
├── examples/                                    示例：从1个孔到2万个孔
├── tools/                                       CI 检查、README 检查和图片工具
├── images/                                      横幅图、两张图片和屏幕截图
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── build.sh build.bat                           构建和测试脚本
├── run.sh run.bat                               启动程序
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        Rust 包及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 在一台 Bungard CCD MTC 上运行过三个轴的回参考点、每个轴的运动和一个完整的钻孔作业。主轴、吸尘器、换刀、每毫米步数（只与原版配置核对过）以及其他任何内容都不宣称已测试。
* `docs/PROTOCOL.md` 仍列出协议中属于假设的部分；协议层在被解锁之前拒绝移动任何东西。
* 文件读取器只用为测试编写的小型示例文件试过，没有用真实电路板的文件试过。
* 服务器连接（`connection = server`）只在模拟器上练过。
* ATC 型号的换刀器尚未在真实机器上运行；XL 型号不在范围内。中文和日文需要系统字体中有 CJK 字体。

**下一步**

* 在机器上确认每毫米步数、主轴、吸尘器输出和换刀。
* 用真实电路板的文件试验文件读取器。
* 在真实机器上试用 ATC 型号的换刀器。
* 待 [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) 的 Excellon 读取器就绪后，用它替换自带的读取器。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): 铣削姊妹项目；使用本项目的协议、屏幕和语言
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): 套件共享的 Excellon 和 G-code 读取器
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): 套件的项目容器和机器遥测类型
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD)：装在机器箱内的 ESP32-S3 节点（以太网或 Wi-Fi），通过自己的串口发出步进，时序是 USB 适配器保持不了的，并读取机器的指示灯、控制主轴驱动器；它有自己的网页面板
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)： EH3D 家族的中心：接收本程序（`connection = server`）和其他客户端的作业，并通过节点在机器上执行

## 📚 文档

* [协议说明](docs/PROTOCOL.md): 已知的控制单元驱动方式，以及哪些仍是假设。
* [连接与调整](docs/CONNECTION.md)：机器文件、三种连接方式和每个值 ([示例](docs/machine.cfg.example))
* [经典界面](docs/CLASSIC.md)：如何复现并核对 MS-DOS 程序的界面
* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [第三方声明](docs/THIRD_PARTY_NOTICES)： 构建程序所用的 crate、它们的许可证和版权声明。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。

## 🤝 参与贡献与社区

* 提交 Pull Request 之前请运行 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --features gui,console -- -D warnings`、`cargo test --workspace` 和 `python -I tools/ci_validate.py`：必须全部通过。参见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字时要同步修改全部八个文件，两张图片由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 不要把仅在模拟器上试过的东西描述为已在机器上运行。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
