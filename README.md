# 桂师校园网自动登录

桂林师范学院校园网自动登录工具。当前主版本为 Rust 实现，后台内存占用降至1mb，旧版 C# 1.1 源码归档于 `src/`。

## 预览

![软件截图](docs/screenshot.png)

## 功能

- 桂林师范学院校园网自动登录 / 断线重连

## 下载

前往 [发行版](../../releases) 页面下载 `GuishiNetLogin-v2.0.0.exe`，双击后按提示安装或更新。

## 仓库结构

- `rust/` — Rust 主程序源码
- `src/` — 旧版 C# 1.1 源码（归档，不再更新）
- `docs/` — 文档资源

## 构建（Rust）

要求：Rust（MSVC 工具链）、Visual Studio Build Tools、Windows SDK。

```bash
cd rust
cargo build --release
```

产物：`rust/target/release/GuishiNetLogin.exe`（`.cargo/config.toml` 已配置静态链接 CRT）。

旧版 C# 构建：`cd src && build.bat`（.NET Framework 4.x）。

## 环境要求

- Windows 10 2004 及以上 / Windows 11（x64）

## 开源协议

本项目基于 **GPL v3** 协议开源，欢迎 Fork、修改和贡献。

使用、修改或分发本项目的衍生作品时，需遵循 GPL v3 协议条款（衍生作品同样必须开源）。
