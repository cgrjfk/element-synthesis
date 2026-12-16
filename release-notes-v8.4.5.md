# 元素合成 v8.4.5 桌面版 / Element Synthesis v8.4.5 Desktop

通知只弹一个，资料库不再乱滚，目标不再偷换。

- 通知单队列根治：toast / 成就 / 发现卡 / 全服首发现横幅全部进同一队列，同一时刻只显示一个（kitty 气泡除外）；同类新消息顶掉正在播的，首发现顶掉一切，普通 toast 排队超 1.6 秒直接丢弃永不迟到；同一次合成的目标/每日结果并入发现卡描述，不再另排一条数步后才弹
- 资料库不再乱滚：重渲染复用同一批 DOM 节点只调顺序，不再清空重建把滚动位置钳掉；预览点击、进出菜单都保持滚动位置，鼠标按下不抢焦点滚动；新发现精确滚到它本人完整可见
- NEW 规则统一并持久化：最近发现、尚未查看/使用过的元素挂 NEW，最多 12 个，用过/看过即消；重载后与离开时一致，不再全清，旧存档兼容
- 目标解释进目标条：被替换时 HUD 目标条内直接写明「X 还合不出，先合这个更近的」（之前只藏在菜单里，游玩时看不见，才像静默偷换）；8 语言
- Goal complete 只报真目标：合出目标链上的其他元素改中性里程碑措辞（8 语言），不再明明不是目标却报完成；目标切换必有提示且与目标条一致
- 其余内容不变：本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素，遮罩保持？？？全语言；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

One notification at a time, a library that stops jumping, and goals that explain themselves.

- Single notice queue, rooted: toasts, achievements, discovery cards and global-first banners all share one queue — only one shows at a time (kitty's bubble excepted). Newer same-kind notices preempt, first-discovery preempts everything, ordinary toasts queued over 1.6s are dropped and never pop up stale. Goal/daily results from the same craft merge into the discovery card instead of queueing a late toast
- The library stops jumping: re-renders reuse the same DOM nodes and only reorder them, instead of clearing and rebuilding (which clamped scroll position). Preview clicks and menu trips preserve scroll, mouse presses no longer focus-scroll the list, and a new discovery scrolls precisely into full view
- NEW badges, one rule, persisted: recently discovered elements you haven't viewed or used yet, capped at 12, clearing when viewed or used. Reloading keeps them exactly as you left them; old saves still load
- Goal substitutions explain themselves in the goal bar: “Rainbow isn't craftable yet — this one's closer” now sits in the HUD goal card itself (it used to hide in the menu, which is why swaps felt silent), in all 8 languages
- “Goal complete” only for the actual goal: crafting another chain element uses neutral milestone wording (8 languages) instead of falsely reporting completion; goal switches always announce and match the goal bar
- Everything else unchanged: 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue, ？？？ masking in every language; old saves compatible
