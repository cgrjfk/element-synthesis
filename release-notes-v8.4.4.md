# 元素合成 v8.4.4 桌面版 / Element Synthesis v8.4.4 Desktop

遮罩改回？？？，台面不叠罗汉，通知不迟到，目标不偷换。

- 遮罩词全语言改回？？？：something / なにか / 무언가 / algo / quelque chose / etwas 全部退役，合成游戏里？？？才是通用语言；冷知识不再遮罩（只在已发现元素上出现，提到其他事物是内容本身），句子不再被打碎
- 台面生成真避重叠：全台面网格搜空位（不再中心成簇），细网格+边缘对齐候选位，塞满时先自动整理再放新元素；自动整理避开顶部通知区，整排不再贴顶被盖
- 通知即时显示：新 toast 直接顶掉正在播的，排队超 1.2 秒过期丢弃，绝不数步后弹过时消息；发现横幅/首发现横幅顶掉普通通知，不再四处同时弹；kitty 不再借用每日台词误报挑战完成
- 章节目标加滞后：选定的更近目标坚持到完成或原目标可合，不再静默跳变；被替换时目标条先写明「X 还合不出，先合这个」；目标切换有明确 toast
- 资料库 Recent 精确滚动：合成出新元素时滚到它本人（不再滚到挂 NEW 的旧元素），预览点击不跳动，Undo 不打乱顺序；NEW 只保留最近 12 个，用过/看过即消
- 英文小错根治：引号后空格（crafted “Graphite” .）、单复数（1 kind / 1 chapter，含西/法/德）；桌面文案说 Click、触屏说 Tap，按指针类型区分
- 图标辨识：氧/烟、二氧化碳/灰烬/雾、碳、甲烷换 distinct 图标；长名字单行省略不再断行
- 其余内容不变：本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

Masking is ？？？ again, the bench stops stacking, notifications arrive on time, and goals stop swapping behind your back.

- Mask word reverted to ？？？ in every language: something / なにか / 무언가 / algo / quelque chose / etwas are retired — ？？？ is the genre's universal language. Trivia facts are no longer masked (they only appear on discovered elements; naming other things is the content), so sentences stop shattering
- Bench spawns truly avoid overlap: full-bench grid search instead of clustering at the center, fine grid plus edge-aligned candidates, and a full bench auto-tidies before placing a new token. Tidy keeps clear of the top notification zone
- Notifications are instant: a new toast preempts the one showing, anything queued over 1.2s is dropped, nothing stale pops up steps later. Discovery and first-discovery banners supersede normal toasts instead of four things firing at once; kitty no longer borrows the daily line and false-reports a completed challenge
- Chapter goals have hysteresis: a chosen closer goal sticks until done or the original becomes craftable, no more silent swapping. The goal bar explains substitutions first, and goal switches get an explicit toast
- Library Recent scrolls precisely to the newly crafted element (not to an old NEW badge), preview clicks don't jump the list, Undo preserves order, and NEW badges cap at the latest 12, clearing when used or viewed
- English nits rooted out: quote spacing (crafted “Graphite” .), singular/plural (1 kind / 1 chapter, also es/fr/de); desktop copy says Click, touch says Tap, by pointer type
- Distinct icons for Oxygen/Smoke, CO₂/Ash/Fog, Carbon, Methane; long names ellipsize on one line instead of breaking
- Everything else unchanged: 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue; old saves compatible
