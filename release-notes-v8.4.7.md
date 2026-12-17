# 元素合成 v8.4.7 桌面版 / Element Synthesis v8.4.7 Desktop

风格回调、bug 修复保留：观感回到 v8.4.2 的热闹，v8.4.3–v8.4.6 的修复一个不动。

- kitty 回到大窗口：192px 宽、气泡 13px，左下角存在感拉满（移动端保持 84px 防遮挡）；kitty 原样、台词不变
- 大发现庆祝层恢复：大发现卡出现时不清普通 toast，大卡 + toast + kitty 气泡同屏庆祝；普通通知仍单队列、成就仍永不过期必播
- 自动整理靠上：整理行回到通知区下方靠上对齐，不再垂直居中留一片空台面；仍避开 kitty 与通知区、零重叠
- 提示面板恢复大尺寸：560px 宽、14.5px 字、不透明背景；通知播出时上移让位逻辑保留
- 选中态减细：去掉 ✓ 角标、描边减细到可辨识，点击合成/取消逻辑不变
- bug 修复全部保留：资料库顺序冻结 + 视觉锚点补偿（点下方元素 0px 位移）、NEW 真·最近发现、成就永不过期、？？？遮罩全语言、目标条解释与 Goal complete 措辞
- 其余内容不变：本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

Style restored, bug fixes kept: the lively v8.4.2 look is back, and every v8.4.3–v8.4.6 fix stays.

- Kitty is big again: 192px window, 13px speech bubble, full presence in the corner (mobile stays 84px to avoid occlusion); same kitty, same lines
- Big-discovery celebration layer restored: the big card no longer clears the ordinary toast — card + toast + kitty bubble celebrate on screen together; ordinary notices still single-queue, achievements still never expire
- Tidy aligns to the top: rows sit right below the notice area instead of floating mid-bench with empty space above; still avoids kitty and the notice area, zero overlap
- Hint panel back to full size: 560px wide, 14.5px text, opaque background; it still slides up out of the way while a notice plays
- Selection outline slimmed: no more ✓ badge, thinner outline that's still easy to spot; click-to-combine/cancel unchanged
- All bug fixes kept: frozen library order + visual-anchor scroll compensation (0px shift when clicking lower items), NEW means recently discovered, achievements never expire, ？？？ masking in every language, goal-bar explanation and Goal complete wording
- Everything else unchanged: 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue; old saves compatible
