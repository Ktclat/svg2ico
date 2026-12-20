# 🎨 svg2ico

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red)](LICENSE)
![GitHub top language](https://img.shields.io/github/languages/top/Ktclat/svg2ico)
![GitHub release (latest by date)](https://img.shields.io/github/v/release/Ktclat/svg2ico)

一个极简、高性能的 SVG 转 ICO 工具，专为 Windows 开发设计。

基于 Rust 编写，解决了常见的透明度渲染问题，支持拖拽操作，一键生成包含全套标准尺寸的高质量图标。

## ✨ 核心特性

- **💎 完美透明度**：内置色彩修正算法（去预乘 Alpha），完美修复了 SVG 转 ICO 时常见的**透明边缘发黑/白边**问题。
- **🖱️ 拖拽即用**：无需命令行知识，直接将 `.svg` 文件拖到 `.exe` 上即可转换。
- **📦 零依赖**：单文件运行，无需安装 ImageMagick、Python 或其他运行库。
- **📏 全尺寸包含**：生成的 ICO 文件内部自动包含 `16, 24, 32, 48, 64, 128, 256` 像素全套尺寸，完美适配 Windows 列表、任务栏及超大图标显示。
- **⚡ 极速渲染**：基于 `resvg` 和 `tiny-skia` 引擎，毫秒级转换。

## 📥 下载安装

前往 **[Releases 页面](https://github.com/Ktclat/svg2ico/releases)** 下载最新的 `svg2ico.exe`。

## 🛠 使用方法

### 方法 1：拖拽操作（推荐）
这是最简单的用法：
1. 下载并解压 `svg2ico.exe`。
2. 选中你的 `logo.svg` 文件。
3. 将其 **拖拽** 到 `svg2ico.exe` 图标上松手。
4. 程序会弹出窗口显示进度，并自动在同目录下生成 `logo.ico`。

### 方法 2：命令行调用
适合集成到脚本或批处理中：

```powershell
# 基本用法
svg2ico.exe path/to/icon.svg

# 示例
.\svg2ico.exe C:\Assets\app_logo.svg
```
## 📦 本地编译

如果你想自己修改代码或编译：

1. 安装 [Rust](https://www.rust-lang.org/) 环境。
2. 克隆仓库：
   ```bash
   git clone [https://github.com/](https://github.com/)[Ktclat]/svg2ico.git
   cd svg2ico
    ```

3. 编译发布版本：
```Bash
    cargo build --release
```

4. 在`target/release`目录下获取可执行文件。

## 📄 许可证
* 本项目自有内容采用 [MITNC-1.0](LICENSE)。

<p align="center"> 如果是这个工具帮到了你，欢迎点一个 ⭐️ Star！ </p>

本仓库中 Ktclat 有权重新授权的原创内容，自本次变更起采用 [MITNC-1.0](LICENSE)（MIT + NO CLAUDE，排除 Anthropic 及其相关方，不是 OSI 开源许可证）。第三方内容仍适用各自原许可；已按 MIT 发布的历史版本不受影响。
