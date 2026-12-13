# 元素合成 · 桌面版打包（Tauri 2.x）

《元素合成：从氢到宇宙》（Element Synthesis）的桌面打包工程，目标 Steam 上架。
游戏本体仍是仓库根目录的单文件 `index.html`（371 元素 / 483 配方 / 8 语言），
这里只用 Tauri 2.x 把它装进原生窗口，不改游戏代码、不引入前端构建链。

窗口：默认 1280×800，最小 960×540，可缩放，支持全屏（见下「全屏」）。
产品名 `Element Synthesis`，identifier `com.cgrjfk.element-synthesis`。

## 目录结构

```
desktop/
├── package.json              # @tauri-apps/cli + dev/build/sync 脚本
├── sync.sh / sync.ps1        # 把 ../index.html 同步到 dist/（无 Node 也能用）
├── scripts/
│   ├── sync.mjs              # npm run sync 的跨平台实现
│   └── make-placeholder-icon.mjs  # 生成占位图标 app-icon.png
├── dist/index.html           # 游戏本体副本（同步产物，勿手改）
├── SAVE.md                   # 存档方案：localStorage 风险 + 文件存档 + Steam 云
└── src-tauri/
    ├── tauri.conf.json       # 产品名/窗口/bundle/图标配置
    ├── Cargo.toml            # tauri 2.x 依赖
    ├── build.rs
    ├── capabilities/default.json
    ├── icons/                # tauri icon 生成的图标（见下）
    └── src/
        ├── main.rs           # 入口（Windows 隐藏控制台）
        └── lib.rs            # 窗口启动 + read_save/write_save 命令
```

## 前置依赖（各平台）

通用：

- **Node.js 20+**（含 npm）
- **Rust stable**：用 [rustup](https://rustup.rs) 安装，`rustc --version` 能跑即可

### Windows

- **Microsoft C++ Build Tools**（Visual Studio Installer 里勾选「使用 C++ 的桌面开发」）
- **WebView2 Runtime**：Win10/11 一般已预装；没有的话从微软官网装 Evergreen 版。
  注意 Steam 玩家机器上同样依赖 WebView2，见下「Steam 备注」。

### macOS

- **Xcode Command Line Tools**：`xcode-select --install`
- 如需同时支持 Intel + Apple Silicon（universal 包），加装两个 target：
  `rustup target add aarch64-apple-darwin x86_64-apple-darwin`

### Linux（Debian/Ubuntu）

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

（Tauri 2 在 Ubuntu 22.04+ 用 WebKitGTK 4.1；其它发行版包名见 Tauri 官方 prerequisites 文档。）

## 同步游戏本体到 dist/

Tauri 打包的是 `desktop/dist/index.html`（`tauri.conf.json` 里 `build.frontendDist = "../dist"`），
**不是**根目录的 `index.html`。改完游戏后、构建前必须同步，任选一种：

```bash
npm run sync                 # 在 desktop/ 下，跨平台（推荐）
bash desktop/sync.sh         # macOS / Linux / Git Bash，任意目录可跑
powershell -ExecutionPolicy Bypass -File desktop\sync.ps1   # Windows
cp index.html desktop/dist/index.html                        # 手动也行
```

`npm run dev` / `npm run build` 会自动先跑一次 sync，不用手动。
直接敲 `npx tauri build` 则不会自动同步，注意别打出旧版本。
`dist/index.html` 是同步产物，**不要直接编辑它**，改根目录 `index.html` 再同步。

## 本地开发

```bash
cd desktop
npm install        # 首次会生成 package-lock.json，建议提交进仓库
npm run dev        # 同步 dist + 启动桌面窗口（热重载不适用：改完 index.html 重跑即可）
```

## 构建安装包

```bash
cd desktop
npm run build          # release 构建，bundle.targets = all
npm run build:debug    # debug 构建，排查问题用
# macOS universal 包：
npx tauri build --target universal-apple-darwin
```

产物在 `desktop/src-tauri/target/release/bundle/` 下（universal 包在
`target/universal-apple-darwin/release/bundle/`）：

| 平台 | 产物 |
|---|---|
| Windows | `msi/*.msi`、`nsis/*-setup.exe` |
| macOS | `macos/Element Synthesis.app`、`dmg/*.dmg` |
| Linux | `deb/*.deb`、`rpm/*.rpm`、`appimage/*.AppImage` |

GitHub Actions 矩阵构建见仓库 `.github/workflows/build-desktop.yml`：
推 `v*` tag 或在 Actions 页面手动触发，三平台并行构建并上传 artifacts；
tag 触发时还会把安装包挂到同名 GitHub Release 上。

## 图标

`tauri.conf.json` 的 `bundle.icon` 指向 `src-tauri/icons/` 下的
`32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.icns`、`icon.ico`。
这些文件**还没有生成**（仓库里只有 `icons/README.md` 占位说明），
首次构建前先生成，否则构建会因缺图标报错：

```bash
cd desktop
# 1) 准备一张 1024x1024 的 PNG 源图，放到 desktop/app-icon.png
#    暂时没美术图可用占位图（深空底 + 金色原子核 + 青色轨道）：
npm run icon:placeholder        # 生成 desktop/app-icon.png
# 2) 从源图生成全套图标到 src-tauri/icons/
npx tauri icon app-icon.png
# 3) 把 src-tauri/icons/ 里生成的文件提交进仓库
```

CI 里如果 `src-tauri/icons/icon.ico` 不存在，会自动用
`desktop/app-icon.png`（没有就先生成占位图）跑 `tauri icon`，
所以没提交图标也能构建出包——但上 Steam 前请换成正式美术图并提交图标，
别把占位图发出去。

## 全屏

窗口默认非全屏、可缩放。`capabilities/default.json` 已放行
`core:window:allow-set-fullscreen` / `allow-is-fullscreen`，
前端可通过全局 Tauri API 切换（`tauri.conf.json` 已开 `withGlobalTauri`，
单文件游戏没有打包器，这是为了不用 `@tauri-apps/api` 也能调）：

```js
const win = window.__TAURI__?.window?.getCurrentWindow();
await win?.setFullscreen(!(await win.isFullscreen()));
```

（游戏里目前还没有全屏按钮/F11 绑定，需要时按上面接即可；
macOS 上系统自带的绿色按钮全屏不受此影响。）

## 版本号

三处保持一致，发布时一起改：`desktop/package.json`、
`desktop/src-tauri/Cargo.toml`、`desktop/src-tauri/tauri.conf.json`
（当前与游戏本体对齐为 `7.1.0`）。打 tag 用 `v7.1.0` 这种格式触发 CI 发版。

## 存档

桌面版存档方案（localStorage 在 WebView 里的持久化位置与风险、
迁移到 app data 目录 `save.json` 的 Rust 命令与前端桥接代码、
Steam Auto-Cloud 配置）见 [SAVE.md](./SAVE.md)。
Rust 侧的 `read_save` / `write_save` 命令已实现并注册，
前端桥接代码还没接进 `index.html`，接入前桌面版仍走 localStorage。

## Steam 备注（上架前待办）

- **Depot 内容**：Steam 一般上传未打包的程序本体而不是安装包——
  Windows 用 `target/release/Element Synthesis.exe`、macOS 用 `.app` 包、
  Linux 用二进制或 AppImage；msi/nsis/dmg/deb 主要是给官网/itch 分发用。
- **WebView2 依赖（Windows）**：玩家机器需要 WebView2 Runtime。
  可在 Steam 后台配 Common Redistributables，或用 Tauri 的
  `bundle.windows.webviewInstallMode`（如 `downloadBootstrapper`）让安装包代装；
  若只发裸 exe，需在商店页/启动脚本里处理缺失情况。
- **签名**：macOS 上架需 Developer ID 签名 + 公证（notarization），
  Windows 建议代码签名减少 SmartScreen 拦截；CI 里目前未配置签名，
  证书就绪后再给 workflow 加 secrets。
- **字体**：`index.html` 从 Google Fonts 加载字体，桌面版离线/弱网时
  会回退系统字体（能玩，字形略有差异）。上 Steam 前建议把字体子集
  内嵌或随包分发，顺带可收紧 `tauri.conf.json` 里现在为 `null` 的 CSP。
- **identifier 不要改**：`com.cgrjfk.element-synthesis` 决定存档目录
  （见 SAVE.md），发布后再改等于玩家丢档。
