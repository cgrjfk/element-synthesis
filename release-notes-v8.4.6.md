# 元素合成 v8.4.6 桌面版 / Element Synthesis v8.4.6 Desktop

资料库真的不跳了，成就不会再被吞，NEW 回到「最近发现」。

- 资料库视觉冻结：顺序只在首次/切换排序时定一次，点击、预览、合成、进出菜单都不再重排；重渲染用视觉锚点补偿滚动偏移，新元素插到表头时可见行纹丝不动；新发现滚到行对齐位置完整可见，不再半截裁切
- 成就永不过期：成就通知不再有待播过期，队列满也挤不掉，被首发现顶掉会重新排队，大发现卡关掉后必播——快速连合时猫/黑洞这类成就不会再被队列吞没
- NEW 回到真·最近发现：最近发现的元素挂 NEW，在台面用作原料（成功或失败）、点资料库、看详情任一发生即清除，最多 12 个，持久化，重载一致
- 提示面板让位：通知播出时提示面板自动上移，不再与 toast 同屏重叠、压住发现卡；通知结束自动恢复
- 清理重复定义：toast/成就横幅/成就解锁的旧重复函数已删，只保留统一通知队列版
- 其余内容不变：本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素，遮罩保持？？？全语言；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

The library truly stops jumping, achievements can't be swallowed, and NEW means "recently discovered" again.

- Library visually frozen: order is set once (first load / sort switch); clicks, previews, crafts and menu trips never reorder it. Re-renders compensate scroll offset with a visual anchor, so when a new element inserts at the top the visible rows don't move a pixel; new discoveries scroll to a row-aligned position in full view, no half-clipped rows
- Achievements never expire: no queue TTL, never squeezed out by a full queue, re-queued if preempted by a first-discovery banner, and guaranteed to play after a big discovery card closes — Cat/Black Hole achievements can no longer vanish during fast chains
- NEW means recently discovered again: fresh discoveries carry NEW until used as an ingredient on the bench (success or failure), clicked in the library, or viewed in detail — capped at 12, persisted, consistent across reloads
- Hint panel yields: while a notice plays, the hint panel slides up out of the way instead of overlapping the toast and covering the discovery card; it returns when the notice ends
- Dead code removed: the old duplicate toast/achievement functions are gone; only the unified notice-queue versions remain
- Everything else unchanged: 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue, ？？？ masking in every language; old saves compatible
