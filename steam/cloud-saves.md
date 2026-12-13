# 《元素合成：从氢到宇宙》Steam Auto-Cloud 云存档配置

> 目标：玩家在任意一台登录同一 Steam 账号的电脑 / Steam Deck 上打开游戏，进度（371 元素解锁、成就、研究点、每日挑战记录、限时冲刺/目标竞速成绩、语言与夜间模式等设置）自动跟随。
> 方案选型：用 **Steam Auto-Cloud**（后台配置路径，Steam 客户端自动同步文件），不接 ISteamRemoteStorage 代码接口——本作是单文件存档，Auto-Cloud 足够且零代码侵入。代价：冲突处理由 Steam 客户端弹窗决定，游戏内只能做文件层面的兜底（见第 4 节）。

## 1. 前提：存档先落文件

网页版存档在浏览器 `localStorage`，桌面封装（Electron / Tauri 等）后必须改为写本地文件，否则 Auto-Cloud 无文件可同步。

- 存档文件名固定为 **`save.json`**，一个文件装全部：解锁元素、成就、统计（失败次数、连击纪录等）、研究点、每日挑战完成记录、冲刺/竞速最佳成绩、设置（语言、夜间模式、音效）。不要拆多文件，减少同步不一致的概率。
- 文件内带元信息：`version`（存档格式版本）、`savedAt`（毫秒时间戳）、`checksum`（内容校验和）、`playtimeSec`。冲突兜底和导入校验都靠这几个字段。
- **原子写**：先写 `save.json.tmp`，写完校验后再重命名覆盖 `save.json`。直接覆盖写到一半崩溃/断电会把云端好存档也同步成坏文件。
- 写盘节流：合成连击时不要每次合成都写盘+触发同步，合并为「事件后 1–2 秒防抖写一次」或关键节点（解锁新元素、模式结算、退出）写盘。
- 首次启动迁移：若检测到旧 `localStorage` 存档（网页版迁移场景）或导出码，提示玩家导入后再生成 `save.json`，不要静默覆盖已有 `save.json`。

## 2. 三平台存档路径

应用标识统一用 `com.cgrjfk.element-synthesis`（与 GitHub 账号 cgrjfk 对应；封装工具的 appId / identifier 必须与此一致，否则实际落盘路径和下表对不上）。

| 平台 | 存档文件完整路径 | Auto-Cloud 根路径（Root） | 相对路径（Path） | 文件模式（Pattern） |
|---|---|---|---|---|
| Windows | `%APPDATA%\com.cgrjfk.element-synthesis\save.json` | `WinAppDataRoaming` | `com.cgrjfk.element-synthesis` | `save.json` |
| macOS | `~/Library/Application Support/com.cgrjfk.element-synthesis/save.json` | `MacAppSupport` | `com.cgrjfk.element-synthesis` | `save.json` |
| Linux（含 Steam Deck 原生构建） | `~/.local/share/com.cgrjfk.element-synthesis/save.json` | `LinuxXdgDataHome` | `com.cgrjfk.element-synthesis` | `save.json` |

后台填写要点：

- 在 Steamworks「应用 → Steam 云」里为三平台各加一条 Auto-Cloud 路径，Root / Path / Pattern 照上表填；勾选「启用 Steam 云」并保存、发布。
- **跨平台同步靠「相对路径一致」**：三条配置的 Path + Pattern 相同（`com.cgrjfk.element-synthesis/save.json`），Steam 才会把 Windows 上传的文件下发到 macOS/Linux 的对应位置。任何一条写错，玩家换平台就丢档。
- 不要把 Pattern 写成 `*.json` 或 `*`：会把临时文件、日志、缓存一起同步，徒增冲突和配额占用。只同步 `save.json` 一个文件。
- 封装工具的实际 userData 目录要实测核对：Electron 默认是 `%APPDATA%\<productName>`，Tauri 是各平台 appData + identifier。若与上表不一致，要么改封装配置对齐上表，要么改上表对齐实际——二选一，但三平台相对路径必须一致。

### Steam Deck / Proton 特别说明

- 若只发 Windows 构建、Deck 上走 Proton：存档实际落在 Proton 前缀里 `~/.local/share/Steam/steamapps/compatdata/<AppID>/pfx/drive_c/users/steamuser/AppData/Roaming/com.cgrjfk.element-synthesis/save.json`，Auto-Cloud 按 Windows 路径配置即可自动映射，**不要**再单独加 Linux 路径（会造成两份存档互相覆盖）。
- 若发原生 Linux 构建：用上表 Linux 路径，Deck 与桌面 Linux 共用同一条配置。
- 二选一并在 `deck-checklist.md` 的自查中实测：Deck 上玩一局 → 桌面端打开看进度是否跟随，反之亦然。

## 3. 配额建议

`save.json` 内容是 ID 列表 + 统计数字，371 元素全解锁也只是几十 KB 量级（以实际导出码体积实测为准）。

| 项目 | 建议值 | 理由 |
|---|---|---|
| 每用户云配额（Quota） | **5 MB** | 远超单存档体积，留足格式升级余量；设太小（如默认极小值）将来加字段可能超限，设太大无收益 |
| 最大文件数 | **10** | 实际只同步 1 个文件；留余量给将来可能拆分的设置文件，但别开太大掩盖误同步缓存的问题 |
| 单文件大小预期 | < 200 KB | 超过 1 MB 说明混入了不该存的东西（如截图、日志），应排查而非扩配额 |

注意：配额在后台改小不会删除玩家已有云文件，但新同步可能失败——配额一次设够，不要事后调小。

## 4. 冲突处理

冲突场景：两台机器都离线玩过、或一台没退出游戏另一台就开玩，本地与云端 `save.json` 都变了。

1. **第一层（Steam 客户端）**：启动游戏前 Steam 检测到冲突会弹窗让玩家选「本地存档」还是「云端存档」，并显示各自的修改时间。这是 Auto-Cloud 的标准行为，游戏内无法拦截——所以 `savedAt` 必须真实反映最后游玩时间，玩家才能选对。
2. **第二层（游戏内兜底）**：无论选了哪份，游戏读档时做完整性校验：
   - JSON 解析失败或 `checksum` 不符 → 不覆盖、不清空，提示玩家存档损坏并提供「从导出码恢复」入口（见第 5 节）；同时把坏文件改名为 `save.corrupt.<时间戳>.json` 留在本地（不参与同步）供排查。
   - `version` 高于当前游戏可读版本（在新版游戏上玩过又回旧版）→ 提示升级游戏，不要降级改写存档。
3. **合并策略（可选增强）**：若后续想做得更好，可在本地保留 `save.backup.json`（不同步）记录上次成功同步的存档指纹；发现本地与云端都偏离指纹时，游戏内弹窗提供「合并」选项：解锁元素/成就/每日记录取并集，研究点、统计取较大值，设置取较新一份。合并前先把两份原件都备份到本地。**没有合并功能时，绝不要自动用旧档覆盖新档**——宁可让玩家在 Steam 弹窗里选。
4. **退出时序**：玩家关闭游戏后 Steam 才上传存档。游戏要快速、干净地退出（写完盘再退），避免玩家关机时上传未完成；也不要在后台常驻进程占着存档文件。

## 5. 与存档导出码的关系

游戏已有「导出/导入存档码」功能（v6.1 加入），与云存档是互补关系，不要互相替代：

| | Steam 云存档 | 存档导出码 |
|---|---|---|
| 触发 | 自动，退出/启动时同步 | 手动，玩家复制一串码 |
| 范围 | 同一 Steam 账号的设备之间 | 任意设备、任意版本，含网页版 ↔ Steam 版互迁 |
| 用途 | 日常换机、Deck ↔ 桌面无缝续玩 | 备份、分享进度、网页版老玩家迁移、云存档冲突/损坏时的人工恢复 |
| 风险 | 冲突时选错一份会丢进度 | 码即完整存档，泄露等于把进度给别人；导入会覆盖当前进度 |

规则：

- **导入导出码后必须立即写 `save.json`**，让云端同步到导入后的进度；导入前弹窗确认「将覆盖当前进度」，并自动把被覆盖的存档备份为本地 `save.backup.json`（不同步）。
- 导出码内容与 `save.json` 同源（同一份数据序列化），保证两条通道互通；格式升级时两者一起升 `version`，旧码仍可导入（向前兼容解析）。
- 商店页/游戏内说明里写清：云存档管「同账号自动同步」，导出码管「跨版本迁移与备份」，冲突或丢档时优先用最近一次导出码恢复。
- 成就补解锁：导入或云端下发存档后，按存档数据批量补解锁 Steam 成就（见 `achievements.md` 第 1 节）。

## 6. 上线前验证清单

- [ ] Windows 实机：玩出新解锁 → 退出 → Steam 客户端显示云同步完成；删本地 `save.json` → 重启游戏，进度从云端恢复。
- [ ] 跨平台：Windows 进度能在 macOS / Linux / Steam Deck 上读到（按实际发行的平台组合测）。
- [ ] 冲突演练：两台机器离线各玩一局 → 先后上线，确认 Steam 冲突弹窗出现且时间显示正确，选任一份游戏都能正常读档。
- [ ] 损坏演练：手动改坏 `save.json` → 游戏提示损坏且不清空进度，能用导出码恢复。
- [ ] 配额与路径已在后台发布（不是只保存草稿），且商店页勾选了「Steam 云」功能标签。
- [ ] 玩家在 Steam 客户端关闭该游戏的云同步时，游戏仍能纯本地正常玩、正常存。
