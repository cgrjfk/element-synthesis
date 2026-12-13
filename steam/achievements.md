# 《元素合成：从氢到宇宙》Steam 成就定义

> 适用版本：371 元素 / 483 配方 / 五章目标链（元素→化学→生命→文明→宇宙）/ 8 语言。
> 现有游戏内成就 16 个（`first`、`n25`、`n50`、`n75`、`n95`、`cat`、`boss`、`blackhole`、`ai`、`combo3`、`combo5`、`daily1`、`daily7`、`fail10`、`sprint`、`race`），本文扩到 **37 个** Steam 成就，并给出旧 ID 到 Steam API 名的映射。
> 注意：旧 ID 命名与实际阈值不一致（如 `n25` 实际是解锁 75 种），Steam 侧以本文 API 名为准，不要照抄旧 ID。

## 1. 通用规则

- **API 名**：英文大写 + 下划线，发布后不可改名（改名等于新成就，老玩家进度丢失），上线前一次性定稿。
- **本地化**：Steam 后台每个成就至少填简体中文与 English 两种语言的名称/描述；其余 6 种游戏语言（游戏共 8 语言）建议同步补齐，缺失时 Steam 会回退到英文。
- **隐藏成就**：后台勾选 Hidden，未解锁前玩家只看到「隐藏成就」占位，不剧透猫彩蛋线与黑洞等关键合成。共 **5 个隐藏成就**。
- **进度型成就**：后台为该成就设置进度最大值（Max Progress），游戏内每次进度变化调用统计/进度上报接口（如 `IndicateAchievementProgress` 或统计 Stat 绑定），Steam 客户端会显示 `当前/最大值`。共 **13 个进度型成就**（表中「进度最大值」非 `—` 者）。进度只增不减；读档/导入存档时要把进度补报到不低于存档值，避免云存档换机后进度倒退。
- **解锁时机**：合成成功、章节完成、模式结算等事件发生后立即解锁并落盘，不要等退出游戏才上报；离线解锁由 Steam 客户端在联网后同步，游戏内成就墙也要同步点亮。
- **存档导入**：导入导出码或云存档后，按存档内容批量补解锁已达成的成就（幂等：重复解锁无副作用），但不要因为导入了别人的存档而解锁进度型成就的中间档之外的成就——按存档真实数据逐项判定即可。
- **防刷**：成就本身无奖励、无交易价值，不做强防作弊；但解锁判定只认游戏内事件与存档数据，不接受外部参数直接指定成就 ID。

## 2. 图标需求（每个成就两张）

| 规格 | 说明 |
|---|---|
| 解锁版 | 64×64 px，PNG，彩色。主体居中、四周留约 4 px 安全边距；32 px 缩略显示时仍能辨认轮廓 |
| 未解锁版 | 32×32 px，PNG，灰度版（由解锁版去色 + 压暗生成即可），同时作为游戏内成就墙的小图标源图；若后台上传位要求与解锁版同尺寸，则另导出 64×64 灰度版上传，32×32 留作游戏内使用 |
| 风格 | 与游戏内 emoji 风格统一：大色块、粗轮廓、无小字。图标内不要放文字（8 语言无法通用，且小尺寸不可读） |
| 命名 | `ACH_<API名>_unlocked.png` / `ACH_<API名>_locked.png`，与 API 名一一对应，避免上传错位 |
| 数量 | 37 个成就 × 2 张 = 74 张；隐藏成就同样要备齐两张（解锁后正常显示） |

表中「图标」列给出每个成就的画面母题，美术按母题出图即可。

## 3. 成就表（37 个）

| # | API 名 | 简体中文名 | 简体中文描述 | English Name | English Description | 解锁条件 | 隐藏 | 进度最大值 | 图标母题 |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `FIRST_DISCOVERY` | 初次发现 | 合成出第一个新元素 | First Discovery | Discover your first new element | 任意一次合成产出此前未解锁的元素（对应旧 `first`） | 否 | — | 🌱 幼芽 |
| 2 | `UNLOCK_25` | 小试牛刀 | 解锁 25 种元素 | Getting Warmed Up | Unlock 25 elements | 累计解锁元素数 ≥ 25 | 否 | 25 | 🧪 试管 |
| 3 | `UNLOCK_75` | 小有成就 | 解锁 75 种元素 | A Small Collection | Unlock 75 elements | 累计解锁元素数 ≥ 75（对应旧 `n25`） | 否 | 75 | 🥉 铜牌 |
| 4 | `UNLOCK_150` | 半壁宇宙 | 解锁 150 种元素 | Half a Universe | Unlock 150 elements | 累计解锁元素数 ≥ 150（对应旧 `n50`） | 否 | 150 | 🥈 银牌 |
| 5 | `UNLOCK_250` | 宇宙探索家 | 解锁 250 种元素 | Cosmic Explorer | Unlock 250 elements | 累计解锁元素数 ≥ 250（对应旧 `n75`） | 否 | 250 | 🥇 金牌 |
| 6 | `UNLOCK_ALL_371` | 宇宙毕业 | 解锁全部 371 种元素 | Universe Graduate | Unlock all 371 elements | 累计解锁元素数 = 371（对应旧 `n95`） | 否 | 371 | 👑 皇冠+星系 |
| 7 | `CHAPTER_ELEMENTS` | 万物之始 | 完成第一章「元素」目标链 | In the Beginning | Complete Chapter 1: Elements | 五章目标链第 1 章全部目标达成 | 否 | — | ⚛️ 原子 |
| 8 | `CHAPTER_CHEMISTRY` | 化学反应 | 完成第二章「化学」目标链 | Chemical Reactions | Complete Chapter 2: Chemistry | 五章目标链第 2 章全部目标达成 | 否 | — | ⚗️ 蒸馏瓶 |
| 9 | `CHAPTER_LIFE` | 生命诞生 | 完成第三章「生命」目标链 | Life Emerges | Complete Chapter 3: Life | 五章目标链第 3 章全部目标达成 | 否 | — | 🧬 DNA |
| 10 | `CHAPTER_CIVILIZATION` | 文明之光 | 完成第四章「文明」目标链 | Light of Civilization | Complete Chapter 4: Civilization | 五章目标链第 4 章全部目标达成 | 否 | — | 🏙️ 城市 |
| 11 | `CHAPTER_UNIVERSE` | 征服宇宙 | 完成第五章「宇宙」目标链 | Master of the Universe | Complete Chapter 5: Universe | 五章目标链第 5 章全部目标达成 | 否 | — | 🌌 星系 |
| 12 | `CAT` | 猫奴预备役 | 合出猫 | Cat Servant in Training | Create a cat | 合成出「猫」（对应旧 `cat`） | 否 | — | 🐱 猫头 |
| 13 | `BOSS` | 认清地位 | 合出主子 | Know Your Place | Create the Boss | 合成出「主子」（猫+人类，对应旧 `boss`） | **是** | — | 👑🐱 戴冠的猫 |
| 14 | `POOP_SCOOPER` | 铲屎官 | 合出铲屎官 | The Poop Scooper | Become the poop scooper | 合成出「铲屎官」 | **是** | — | 🧹 铲子 |
| 15 | `CAT_LINE_COMPLETE` | 猫主子全家福 | 集齐整条猫彩蛋线 | The Whole Cat Family | Complete the entire cat easter-egg line | 猫彩蛋线全部元素均已解锁 | **是** | — | 🐾 猫爪印 |
| 16 | `BLACK_HOLE` | 凝视深渊 | 合出黑洞 | Staring into the Abyss | Create a black hole | 合成出「黑洞」（对应旧 `blackhole`） | **是** | — | 🕳️ 黑洞吸积盘 |
| 17 | `AI_SINGULARITY` | 奇点临近 | 合出人工智能 | The Singularity Approaches | Create artificial intelligence | 合成出「人工智能」（对应旧 `ai`） | 否 | — | 🧠 芯片大脑 |
| 18 | `COMBO_3` | 连锁反应 | 达成 3 连击 | Chain Reaction | Reach a 3-combo | 连续成功合成新元素 3 次不断连（对应旧 `combo3`） | 否 | — | 🔥 火焰 |
| 19 | `COMBO_5` | 停不下来 | 达成 5 连击 | Can't Stop Now | Reach a 5-combo | 连续成功合成新元素 5 次不断连（对应旧 `combo5`） | 否 | — | ⚡ 闪电 |
| 20 | `COMBO_10` | 造物主模式 | 达成 10 连击 | Creator Mode | Reach a 10-combo | 连续成功合成新元素 10 次不断连 | **是** | — | 🌟 爆星 |
| 21 | `FAIL_10` | 碰壁专家 | 合成失败 10 次也不放弃 | Wall-Hitting Expert | Fail 10 syntheses and keep going | 累计合成失败 ≥ 10 次（对应旧 `fail10`） | 否 | 10 | 🧱 砖墙 |
| 22 | `FAIL_100` | 实验精神 | 累计合成失败 100 次 | In the Name of Science | Fail 100 syntheses in total | 累计合成失败 ≥ 100 次 | 否 | 100 | 💥 爆炸试管 |
| 23 | `FIRST_HINT` | 灵光一闪 | 第一次用研究点获取提示 | A Flash of Insight | Use research points for a hint for the first time | 首次消耗研究点购买提示 | 否 | — | 💡 灯泡 |
| 24 | `RESEARCH_EARN_100` | 研究员 | 累计获得 100 研究点 | Researcher | Earn 100 research points in total | 累计获得研究点 ≥ 100（上线前按研究点经济实测校准阈值） | 否 | 100 | 🔬 显微镜 |
| 25 | `DAILY_1` | 今日打卡 | 完成一次每日挑战 | Daily Check-In | Complete a daily challenge | 完成任意 1 次每日挑战（对应旧 `daily1`） | 否 | — | 📅 日历 |
| 26 | `DAILY_7` | 坚持一周 | 累计完成 7 次每日挑战 | A Week of Dedication | Complete 7 daily challenges | 累计完成每日挑战 ≥ 7 次（对应旧 `daily7`） | 否 | 7 | 🗓️ 周历 |
| 27 | `DAILY_30` | 月度全勤 | 累计完成 30 次每日挑战 | Perfect Attendance | Complete 30 daily challenges | 累计完成每日挑战 ≥ 30 次 | 否 | 30 | 🏆 奖杯日历 |
| 28 | `SPRINT_FIRST` | 限时冲刺 | 完成一次限时冲刺 | Time Sprint | Complete a Time Sprint run | 完成任意 1 局限时冲刺并结算（对应旧 `sprint`） | 否 | — | ⏱️ 秒表 |
| 29 | `SPRINT_10` | 冲刺常客 | 累计完成 10 局限时冲刺 | Sprint Regular | Complete 10 Time Sprint runs | 累计完成限时冲刺 ≥ 10 局 | 否 | 10 | 🏃 奔跑 |
| 30 | `SPRINT_MASTER` | 冲刺大师 | 单局限时冲刺解锁 20 种新元素 | Sprint Master | Unlock 20 new elements in a single Time Sprint run | 单局冲刺内新解锁元素 ≥ 20（上线前实测校准：应为熟练玩家可达、普通玩家需练习的水平） | 否 | — | 🚀 火箭 |
| 31 | `RACE_FIRST` | 目标竞速 | 完成一次目标竞速 | Target Race | Complete a Target Race | 完成任意 1 次目标竞速并结算（对应旧 `race`） | 否 | — | 🎯 靶心 |
| 32 | `RACE_10` | 竞速常客 | 累计完成 10 次目标竞速 | Race Regular | Complete 10 Target Races | 累计完成目标竞速 ≥ 10 次 | 否 | 10 | 🏁 格子旗 |
| 33 | `RACE_SPEEDRUN` | 闪电合成 | 在 60 秒内完成一次目标竞速 | Lightning Synthesis | Finish a Target Race within 60 seconds | 任意目标竞速用时 ≤ 60 秒（上线前按各目标难度实测校准，必要时限定为指定难度档） | 否 | — | ⚡🎯 闪电靶心 |
| 34 | `ENCYCLOPEDIA_100` | 百科全书 | 查看 100 个元素详情页 | Walking Encyclopedia | View 100 element detail pages | 累计打开不同元素详情页 ≥ 100 个 | 否 | 100 | 📖 打开的书 |
| 35 | `NIGHT_OWL` | 夜猫子 | 在夜间模式下合成出一个新元素 | Night Owl | Discover a new element in night mode | 夜间模式开启状态下合成出新元素 | 否 | — | 🦉 猫头鹰 |
| 36 | `POLYGLOT` | 语言学家 | 切换语言后合成出一个新元素 | Polyglot | Discover a new element after switching language | 将游戏语言切换为非默认语言后合成出新元素（8 语言任一） | 否 | — | 🌐 地球+对话泡 |
| 37 | `EXPORT_SAVE` | 存档备份员 | 导出一次存档码 | Save Keeper | Export a save code | 成功生成并复制/保存一次存档导出码 | 否 | — | 💾 软盘 |

## 4. 旧 ID 映射（迁移用）

| 游戏内旧 ID | Steam API 名 | 备注 |
|---|---|---|
| `first` | `FIRST_DISCOVERY` | |
| `n25` | `UNLOCK_75` | 旧 ID 名不副实，实际阈值 75 |
| `n50` | `UNLOCK_150` | 实际阈值 150 |
| `n75` | `UNLOCK_250` | 实际阈值 250 |
| `n95` | `UNLOCK_ALL_371` | 实际阈值 371（全部） |
| `cat` | `CAT` | |
| `boss` | `BOSS` | Steam 侧设为隐藏 |
| `blackhole` | `BLACK_HOLE` | Steam 侧设为隐藏 |
| `ai` | `AI_SINGULARITY` | |
| `combo3` / `combo5` | `COMBO_3` / `COMBO_5` | |
| `daily1` / `daily7` | `DAILY_1` / `DAILY_7` | |
| `fail10` | `FAIL_10` | |
| `sprint` / `race` | `SPRINT_FIRST` / `RACE_FIRST` | |

新增 21 个：`UNLOCK_25`、五章成就（5）、`POOP_SCOOPER`、`CAT_LINE_COMPLETE`、`COMBO_10`、`FAIL_100`、`FIRST_HINT`、`RESEARCH_EARN_100`、`DAILY_30`、`SPRINT_10`、`SPRINT_MASTER`、`RACE_10`、`RACE_SPEEDRUN`、`ENCYCLOPEDIA_100`、`NIGHT_OWL`、`POLYGLOT`、`EXPORT_SAVE`。

## 5. 后台填写顺序建议

1. 先在 Steamworks 后台「统计与成就」里批量建好 37 个成就（API 名照抄上表），进度型逐个填最大值，隐藏的 5 个勾 Hidden。
2. 填简中 + 英文名称/描述，保存但**先不要发布**（Publish），等构建里接入解锁上报并在测试账号上验证一遍再发布；成就一经发布，玩家即可解锁，改描述可以、改 API 名不行。
3. 上传 74 张图标（64×64 彩色解锁版 + 灰度未解锁版），逐个预览小尺寸辨识度。
4. 用 Steam 客户端测试账号逐项触发：至少覆盖 1 个普通、1 个隐藏、1 个进度型（看进度条是否推进）、离线解锁后联网同步、导入存档码后补解锁。
5. 确认无误后发布成就配置，并与商店页「Steam 成就」功能标签一致。
