# 桂师校园网自动登录

桂林师范学院校园网自动登录工具。当前主版本为 Rust 2.0 实现（原生 Win32 深色界面），旧版 C# 1.1 源码归档于 `src/`。

## 预览

![软件截图](docs/screenshot.png)

## 功能

- 校园网自动登录 / 断线重连（Dr.COM 门户）
- 后台服务常驻托盘：健康探测、失败静默重试、恢复通知
- 图形界面：账号配置、参数设置、诊断测试、注销、开机自启动、卸载
- 安装到 `C:\Program Files\GuishiCampusNet`；支持从 v1.x（含 C# v1.1）自动检测并升级迁移，保留账号配置与运行状态
- 单实例；安装、更新、卸载全部使用消息框交互，无控制台窗口

## 下载

前往 [Releases](../../releases) 页面下载 `GuishiNetLogin-v2.0.0.exe`，双击后按提示安装或更新。

## 仓库结构

- `rust/` — Rust 2.0 主程序源码
- `src/` — 旧版 C# 1.1 源码（归档，不再更新）
- `docs/` — 文档资源

## 构建（Rust 2.0）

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
