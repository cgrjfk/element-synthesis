# 元素合成 v8.4.11 桌面版 / Element Synthesis v8.4.11 Desktop

留言板成绩徽章修复：附带成绩的留言终于把成绩显示出来了。

- 修复成绩徽章不显示：旧服务器保存留言成绩时丢掉了总数，客户端因此把整条成绩隐藏。现在客户端容忍缺总数的旧成绩，显示「已解锁 246」这样的徽章，之前附带成绩的留言立刻能看见
- 服务器同步修复：保存留言成绩时完整保留解锁数、总数和竞速最佳，新留言徽章显示「已解锁 246/408」加竞速成绩（服务器部署后生效）
- 成绩文案 8 种语言齐全
- 其余一切不变：玩法、风格、尺寸、kitty、配方全部保留 v8.4.10 手动选中版；本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

Message-wall stats badge fix: posts with attached stats finally show them.

- Fixed hidden stats badges: the old server dropped the total when saving wall stats, so the client hid the whole badge. The client now tolerates legacy stats without a total and shows badges like "Unlocked 246" — earlier posts with attached stats are visible right away
- Server fixed in step: wall stats now keep unlocked count, total and race best intact, so new posts show "Unlocked 246/408" plus race results (takes effect once the server is deployed)
- Stats copy complete in all 8 languages
- Everything else unchanged: gameplay, style, sizes, kitty and recipes all keep the v8.4.10 manual-selection build; 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue; old saves compatible
