# 像素物理模拟 — 项目结构

## 技术栈

- Godot 4.5.1 (Mono edition)
- Rust + godot-rust (gdext) 0.5, feature `api-4-5`
- MinGW-w64 UCRT (WinLibs / LLVM MinGW via winget)
- 数据文件：RON

## 目录结构

```
pixel-physics-sim/
├── project.godot                  # Godot 项目配置（无 [dotnet] 段）
├── addons/pixelsim/
│   ├── pixelsim.gdextension       # GDExtension 清单
│   └── bin/                       # cargo 编译出的 DLL（gitignored）
│       └── libpixelsim.windows.x86_64.debug.dll
├── rust/                          # Cargo workspace
│   ├── Cargo.toml
│   ├── build.sh / build.ps1       # 一键编译 + 复制 DLL
│   ├── .cargo/config.toml         # 指定 MinGW gcc 作为 linker
│   ├── sim/                       # 纯 Rust 模拟核心（无 Godot 依赖）
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── pixel.rs           # 打包 u32 像素
│   │       ├── material.rs        # MaterialDef 数据模型
│   │       ├── reaction.rs        # 反应规则数据模型
│   │       ├── registry.rs        # 物质 ID 注册表
│   │       ├── dispatch.rs        # 物质行为分发
│   │       ├── world.rs           # 网格 + 活跃像素集 + tick
│   │       └── data.rs            # RON 数据加载
│   └── gdext/                     # 薄 GDExtension 包装层
│       ├── Cargo.toml
│       └── src/lib.rs             # PixelSimNode 暴露给 Godot
├── scenes/
│   └── main.tscn                  # 主场景
└── scripts/
    └── main.gd                    # GDScript 输入 / 测试入口
```

## 构建流程

```bash
cd rust
./build.sh          # Git Bash
# 或
./build.ps1         # PowerShell
```

这会编译 `pixelsim` crate 并把 DLL 复制到 `addons/pixelsim/bin/`。

## 运行

```bash
"/e/软件/Godot_v4.5.1-stable_mono_win64/Godot_v4.5.1-stable_mono_win64/Godot_v4.5.1-stable_mono_win64_console.exe" \
  --headless --path "/d/TestGame/pixel-physics-sim" --quit
```

## 踩坑记录

1. **中文路径**：Rust + MinGW + Git Bash 在中文路径下链接会失败。项目已迁移到 `D:/TestGame/pixel-physics-sim`。
2. **godot-rust API 版本**：godot-rust 0.5 默认针对 Godot 4.6，需要在 `rust/gdext/Cargo.toml` 中启用 `features = ["api-4-5"]` 才能配合 Godot 4.5.1。
3. **Linker**：Windows 上需用原生 MinGW gcc 作为 linker（配置在 `.cargo/config.toml`），不能用 rust-lld，否则 DLL 导出符号异常。
4. **Mono 版 Godot**：可以正常加载 Rust GDExtension，没有兼容性问题。
