# Windows Toolkit (Windows 开发者工具箱)

一个为 Windows 开发者打造的轻量级、便携式、多功能桌面工具箱。基于 **Tauri + Vue 3 + TypeScript + Rust** 构建。

## ✨ 设计理念与特点

*   **绿色便携 (Portable)**：体积小，无需安装，点开即用。所有的配置文件和插件皆可与主程序携带移动。
*   **纯净 GUI**：启动后直接展示现代化图形界面，不带任何 CMD 黑框控制台窗口。
*   **独立扩展 (Plugins)**：内置灵活的本地插件扩展系统，插件管理入口独立展示于右上角，支持用户自行添加、管理和编写自定义 HTML/JS 插件。

---

## 🚀 主要功能

1.  **Host 检测与 Ping 工具**：实时检测主机联通状态与延迟。
2.  **端口检测与扫描**：快速扫描、查看本地或远程端口占用及开放情况。
3.  **用户环境变量管理**：安全地增删改查当前用户的 Windows 环境变量（自动刷新，无需重启电脑）。
4.  **SSL 证书本地生成**：纯本地通过算法生成 RSA 私钥与 X.509 v3 SSL 证书（支持自定义域名、有效期等，开发测试首选）。
5.  **插件管理与运行**：动态加载与安全沙箱运行本地编写的外部插件。

---

## 🔌 插件扩展机制

工具箱支持通过外部 HTML + JS 编写插件并加载运行。

### 1. 插件加载目录

工具箱会按照以下优先级动态探测并加载插件：
*   **便携模式 (Portable)**：可执行程序同级的 `plugins/` 目录。
*   **安装模式 (Installed)**：用户的系统应用数据目录 `%APPDATA%/com.qqkj.windows-toolkit/plugins/`。

> 💡 **自动恢复机制**：
> 首次运行或者检测到插件目录为空时，程序会自动释放并恢复内置的 **“时间戳转换 (timestamp-converter)”** 示例插件，帮助您直接上手。

### 2. 插件开发规范

只需在插件目录下新建一个文件夹（例如 `plugins/my-helper/`），并在其中放入以下两个文件：

#### A. `manifest.json` (插件配置文件)
```json
{
  "name": "我的自定义工具",
  "description": "这是一个用于测试的辅助插件",
  "main": "index.html"
}
```

#### B. `index.html` (插件主体)
编写任何您需要的 HTML、CSS、JS 逻辑（建议所有资源采用内联或单文件形式）。

### 3. 沙箱安全性
所有的插件都在 `iframe` 安全沙箱中渲染运行（配置了严格的 `sandbox="allow-scripts allow-forms allow-popups"` 限制），且由 Rust 后端通过 IPC 通道直接读取源码渲染，彻底规避了浏览器的跨域 (CORS) 限制和 WebView2 自定义协议拦截问题。

---

## 🛠️ 开发与构建

### 前提条件
1.  安装 [Node.js](https://nodejs.org/)。
2.  配置 [Rust 编译环境](https://www.rust-lang.org/) 以及 C++ 构建工具（Tauri 依赖）。

### 开发运行
```bash
# 安装依赖
npm install

# 启动本地开发热重载
npm run tauri dev
```

### 生产打包
```bash
# 打包生成发布版可执行程序与安装包
npm run tauri build
```
打包成功后，将在以下目录生成产物：
*   绿色免安装版 EXE：`src-tauri/target/release/windows-toolkit.exe`
*   MSI 安装包：`src-tauri/target/release/bundle/msi/...`
*   NSIS 便携安装包：`src-tauri/target/release/bundle/nsis/...`

---

## 🤝 开源与反馈

欢迎在日常开发中使用本工具箱，并随时提出您宝贵的意见与贡献！
