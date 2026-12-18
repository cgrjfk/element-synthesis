# 元素合成 v8.4.9 桌面版 / Element Synthesis v8.4.9 Desktop

联网节奏优化：首发现榜不再拉不到、不用旧数据，服务器额度也省着花。

- 首发现榜拉取超时放宽：整榜请求从 7 秒放宽到 30 秒，慢的时候不再放弃拉榜、误用本地旧缓存（猎手榜计数与服务器对不上的问题）
- 自动刷新降频：后台自动拉榜从每分钟一次降到每 5 分钟一次；打开排行榜/首发现榜时仍立即拉最新。离线登记队列的重试节奏不变
- 其余一切不变：风格、图标、配方、bug 修复全部保留；本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

Network pacing fix: the first-discovery board no longer times out into stale data, and server quota goes further.

- Longer board-fetch timeout: fetching the full first-discovery board now allows 30s instead of 7s, so a slow response no longer falls back to a stale local cache (the hunter counts not matching the server)
- Gentler auto-refresh: background board refresh drops from every minute to every 5 minutes; opening the leaderboards or firsts board still fetches immediately. Offline claim-queue retries are unchanged
- Everything else unchanged: style, icons, recipes and bug fixes all kept; 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue; old saves compatible
