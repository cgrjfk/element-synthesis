# 存档方案：从 localStorage 到文件存档 + Steam 云

现状：游戏把存档存在浏览器 `localStorage` 里——
主存档 key `yuan-su-he-cheng-v2`（`index.html` 里 `SAVE_KEY`，
`save()` 写入 `JSON.stringify(buildSaveData())`，`load()` 读出），
语言 key `yuan-su-lang`，损坏备份 key `yuan-su-he-cheng-v2-corrupt-backup`。
网页版这样没问题；桌面版（Tauri WebView）建议迁移到文件存档，理由如下。

## localStorage 在 Tauri WebView 里的持久化位置与风险

Tauri 各平台用系统 WebView，localStorage 落在 WebView 自己的数据目录里，
大致位置（**随 OS / WebView 版本变化，不是稳定 API，不要硬编码依赖**）：

| 平台 | WebView | localStorage 大致位置 |
|---|---|---|
| Windows | WebView2 (Chromium) | `%LOCALAPPDATA%\com.cgrjfk.element-synthesis\EBWebView\Default\Local Storage\leveldb\` |
| macOS | WKWebView | `~/Library/WebKit/com.cgrjfk.element-synthesis/` 下的 WebsiteData 存储 |
| Linux | WebKitGTK | `~/.local/share/com.cgrjfk.element-synthesis/` 下的 WebKit 存储 |

风险：

1. **Steam Auto-Cloud 没法指**：Auto-Cloud 按文件路径同步，
   而 localStorage 是 LevelDB/SQLite 里的一条记录，没有独立文件可指；
   就算指了整个 WebView 数据目录，也会同步一堆缓存、且跨平台格式不互通。
2. **容易被清掉**：清 WebView 数据、卸载重装、系统清理工具、
   WebView 大版本迁移，都可能让 localStorage 消失，玩家无感知丢档。
3. **identifier 一改就丢**：数据目录按 bundle identifier
   （`com.cgrjfk.element-synthesis`）命名，改名等于换了个空存档。
4. **不可见、不可备份**：玩家找不到存档文件，无法手动备份/迁移/发给客服排查；
   现有「存档码导出/导入」是唯一的搬运手段。

结论：桌面版应把存档写成 app data 目录下的独立 JSON 文件，
localStorage 只作缓存/兜底。文件路径稳定、可被 Steam 云同步、玩家可备份。

## 文件存档：save.json

位置：`<app-data-dir>/save.json`，其中 app-data-dir 由 identifier 决定：

| 平台 | 路径 |
|---|---|
| Windows | `%APPDATA%\com.cgrjfk.element-synthesis\save.json` |
| macOS | `~/Library/Application Support/com.cgrjfk.element-synthesis/save.json` |
| Linux | `~/.local/share/com.cgrjfk.element-synthesis/save.json` |

文件内容与现在 localStorage 里 `yuan-su-he-cheng-v2` 的值**完全相同**
（同一份 `JSON.stringify(buildSaveData())`），所以新旧存档互通，
存档码导出/导入也不受影响。

### Rust 侧（已实现，见 src-tauri/src/lib.rs）

两个 Tauri command 已写好并注册在 `invoke_handler` 里：

```rust
#[tauri::command]
fn read_save(app: tauri::AppHandle) -> Result<Option<String>, String> {
    // 读 <app-data-dir>/save.json；文件不存在返回 Ok(None)（首次启动）
}

#[tauri::command]
fn write_save(app: tauri::AppHandle, contents: String) -> Result<(), String> {
    // 校验 JSON 合法后原子写入：先写 save.json.tmp 再 rename 覆盖，
    // 崩溃/断电不会把旧存档写成半截
}
```

完整代码（含 `save_path()` 路径解析与目录创建）见 `src-tauri/src/lib.rs`，
这里不重复贴。自定义 command 不需要在 `capabilities/default.json` 里加权限。

### 前端侧（待接入 index.html 的桥接骨架）

单文件游戏没有打包器，用不了 `@tauri-apps/api` 的 import，
所以 `tauri.conf.json` 已开启 `app.withGlobalTauri: true`，
前端通过 `window.__TAURI__.core.invoke` 调命令；网页版没有这个对象，
自动退回纯 localStorage，同一份 `index.html` 两边都能跑。

接入分两处，都贴合现有代码结构：

**1) 启动时：先把文件存档灌进 localStorage，再走原有 `load()`。**
现有入口是文件末尾的 `try{ init(); }catch(err){...}`，`init()` 第一行调 `load()`。
改成异步预载后再 init（网页版 invoke 不存在，立即 resolve，无延迟）：

```js
const tauriInvoke = window.__TAURI__?.core?.invoke ?? null;

async function preloadDesktopSave(){
  if (!tauriInvoke) return;               // 网页版：什么都不做
  try{
    const fileSave = await tauriInvoke("read_save");
    if (fileSave) {
      // 文件存档为准：灌进 localStorage，load() 原样读
      try{ localStorage.setItem(SAVE_KEY, fileSave); }catch(e){}
    } else {
      // 首次启动文件不存在：把已有 localStorage 存档迁移上文件
      const existing = localStorage.getItem(SAVE_KEY);
      if (existing) await tauriInvoke("write_save", { contents: existing });
    }
  }catch(e){ /* 读文件失败就退回 localStorage，绝不白屏 */ }
}

// 原来是 try{ init(); }catch(err){ ...错误边界... }
// 改为预载完成后 init，错误边界保持不变：
preloadDesktopSave().finally(() => {
  try{ init(); }catch(err){ /* 原有错误边界代码原样 */ }
});
```

注意：`SAVE_KEY` 的定义位置在 `preloadDesktopSave` 之前（脚本中段），
把桥接代码放在 `init()` 定义附近即可，别放到脚本最顶部。

**2) 保存时：`save()` 里顺带写文件（防抖）。**
`save()` 调用很频繁（每次合成都调），文件写要防抖合并；
localStorage 照常同步写，作即时缓存：

```js
let desktopSaveTimer = null;
function scheduleDesktopSave(json){
  if (!tauriInvoke) return;
  clearTimeout(desktopSaveTimer);
  desktopSaveTimer = setTimeout(() => {
    tauriInvoke("write_save", { contents: json }).catch(() => {});
  }, 500);
}

function save(){
  try{
    const json = JSON.stringify(buildSaveData());
    localStorage.setItem(SAVE_KEY, json);
    localStorage.setItem("yuan-su-lang", settings.lang);
    scheduleDesktopSave(json);            // ← 新增这一行
  }catch(e){}
}
```

可选增强：窗口关闭前 flush 一次未写的存档
（监听 `beforeunload` 立即 invoke 一次，不防抖），
避免最后 500ms 内的进度没落盘。Steam 云同步发生在进程退出后，
只要退出前写完文件即可。

冲突策略：同一台机器上文件为准（启动时覆盖 localStorage）；
多设备之间由 Steam 云解决（见下），游戏内不做合并——
存档是单文件全量 JSON，云端冲突时 Steam 会弹窗让玩家选版本。

## Steam Auto-Cloud 配置

在 Steamworks 后台 → 应用 → Steam 云 → Auto-Cloud，为每个平台加一条
指向 `save.json` 的路径（根目录用 Steam 的跨平台根路径变量，
子路径与上表 app-data-dir 对应）：

| 平台 | Auto-Cloud 根目录 | 子路径 | 文件名 |
|---|---|---|---|
| Windows | `WinAppDataRoaming` | `com.cgrjfk.element-synthesis` | `save.json` |
| macOS | `MacAppSupport` | `com.cgrjfk.element-synthesis` | `save.json` |
| Linux | `LinuxHome` | `.local/share/com.cgrjfk.element-synthesis` | `save.json` |

要点：

- 三条路径最终指向同名 `save.json`，且文件内容跨平台一致，
  所以 Windows / macOS / Linux 之间可以互通存档。
- 配额给足：存档是纯 JSON 文本，通常几十 KB 级；
  每用户配额设 1 MB、文件数上限设 4 左右绰绰有余
  （留余量给将来可能的备份文件）。
- 只同步 `save.json`，**不要**把整个 app-data 目录或 WebView
  数据目录加进 Auto-Cloud。
- 上线前用两个 Steam 账号/两台机器实测：A 机玩出进度 → 退出等同步 →
  B 机启动应读到同一进度；并测一次云端冲突弹窗。
- 前提：前端桥接（上一节）已接入且桌面版确实在写 `save.json`；
  没接入前配 Auto-Cloud 只会同步一个不存在的文件。

## 迁移检查清单

- [ ] 把前端桥接代码接进根目录 `index.html`，同步到 `desktop/dist/`
- [ ] 网页版回归：无 `window.__TAURI__` 时行为与现在完全一致
- [ ] 桌面版首次启动：无 save.json 时自动把 localStorage 旧档迁移成文件
- [ ] 桌面版重启：进度从 save.json 恢复；删掉 localStorage 也不丢档
- [ ] 手动改坏 save.json：游戏不白屏（走现有 saveRepaired 修复路径）
- [ ] Steamworks 配 Auto-Cloud 三条路径，双机实测同步与冲突
