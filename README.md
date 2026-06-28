# 像素物理模拟 (Pixel Physics Sim)

Godot 4.5 + Rust GDExtension 实现的 Noita 风格像素物理模拟。

每个像素都是独立模拟的物质：沙子下落、水流动、火燃烧、墙阻挡、火+水→蒸汽。物质行为由 RON 数据文件定义，无需重新编译。

## 特性

- **稀疏活跃像素系统**：只更新变化的像素，跳过静止区域
- **数据驱动**：所有物质（密度、流动性、可燃性、寿命等）和反应规则由 RON 文件定义
- **CPU 模拟**：与现代 Noita 风格相同的实现策略，避免 GPU SIMD 分支发散问题
- **纯 Rust 核心**：`sim` crate 不依赖 Godot，可独立 `cargo test`
- **确定性随机**：xorshift64 状态机，同样的输入同样的种子产生同样的状态

## 项目结构

```
pixel-physics-sim/
├── project.godot                  # Godot 项目配置
├── addons/pixelsim/
│   ├── pixelsim.gdextension       # GDExtension 清单
│   └── data/                      # 数据驱动文件
│       ├── materials.ron          # 物质定义（sand, water, fire, wall, steam）
│       └── reactions.ron          # 反应规则（fire + water → steam）
├── rust/                          # Cargo workspace
│   ├── sim/                       # 纯 Rust 模拟核心
│   └── gdext/                     # GDExtension 包装层
├── scenes/main.tscn               # 主场景
└── scripts/
    ├── main.gd                    # HUD 显示
    └── painter.gd                 # 鼠标/键盘输入处理
```

## 前置依赖

- **Godot 4.5** (.NET / Mono 版本，[下载](https://godotengine.org/download/))
- **Rust** (stable toolchain)
- **MinGW-w64 UCRT gcc** (作为 Rust 的 GNU 工具链 linker)

```powershell
# 通过 winget 安装
winget install --id Rustlang.Rustup
winget install --id BrechtSanders.WinLibs.POSIX.UCRT
```

## 构建

```bash
cd rust
./build.sh          # Git Bash
# 或
./build.ps1         # PowerShell
```

这会：
1. 编译 `pixelsim` GDExtension crate
2. 把生成的 DLL 复制到 `addons/pixelsim/bin/`

## 运行

1. 在 Godot 编辑器中打开项目根目录
2. 按 **F5** 运行

## 操作

| 按键 | 功能 |
|------|------|
| `1` `2` `3` `4` | 切换材质（sand / water / fire / wall） |
| `P` | 暂停 / 恢复 |
| `C` | 清空 |
| `H` | 切换热力图模式 |
| `[` `]` | 调整画刷半径 |
| 鼠标左键 | 绘制 |
| 鼠标右键 | 擦除 |

## 测试

```bash
cd rust
cargo test -p sim
```

3 个单元测试覆盖沙子下落、水流动、火+水→蒸汽反应。

## 已知问题

- Godot Mono + `--headless --import` 模式下加载 GDExtension 会崩溃。请在 GUI 编辑器中打开项目，不要用命令行 `--import`。
- 项目路径必须是纯 ASCII。Rust + MinGW + Git Bash 在中文路径下链接会失败。
- 见 [STRUCTURE.md](STRUCTURE.md) 的"踩坑记录"部分了解详细原因。

## 路线图

- ✅ MVP：沙子 + 水 + 火 + 反应
- ✅ 鼠标绘制输入
- ✅ 热力图可视化
- ⬜ 更多物质（油、酸、冰）
- ⬜ 热重载 RON 数据
- ⬜ Save/Load 状态

## 许可证

TBD
