# 元素合成 v8.4.3 桌面版 / Element Synthesis v8.4.3 Desktop

毛边打磨版：通知不迟到、目标不绕圈、描述不破碎、台面不拥挤。

- Toast 队列再收紧：待播普通通知最多 1 条（新顶旧）、排队超 3.2 秒直接丢弃不再弹过时消息；成就插队优先；全服首发现横幅与 toast/成就互斥，顶部同一时刻只一条
- 章节目标措辞修好：目标没变时说「继续瞄准当前目标」，因更近目标切换时明说「先合更近的目标」，目标栏也会注明哪个目标还合不出
- 元素描述大修：英文含其他元素名的描述全部改写为自包含文案，遮罩不再把句子打碎（CO₂、黑洞、磁场等）；早期元素模板描述逐条唯一化；其他 7 种语言同步扫除同类问题；引号空格、复数（1 check-ins）、小写元素名一并修好
- 台面生成避重叠也避 kitty 窗口：网格搜空位，不再贴边被气泡遮挡；自动整理也避开 kitty 区域；kitty 窗口和气泡缩小
- 资料库 Recent 排序下新解锁元素自动滚入可视区，NEW 徽章不再躲在屏幕外
- 台面计数加标签：「14 ON BENCH · 12 kinds」，后一个数字是种类数
- 点击合成失败不留副本，台面不再越试越挤
- 选中状态更醒目（粗描边 + ✓ 角标），说明文案写清再点或点空处取消；空台面文案改成点选/拖拽都可
- 提示面板缩小半透明，少遮台面
- 其余内容不变：本体 371 元素 / 490 配方 + 免费 kitty 章 30 元素（默认可发现 401）+ 神话序章 7 元素；旧存档兼容

网页版 / Web: https://cgrjfk.github.io/element-synthesis/

---

Polish release: notifications on time, goals that explain themselves, descriptions that read like sentences, and a bench that breathes.

- Toast queue tightened again: at most one pending normal toast (new replaces old), anything queued over 3.2s is dropped instead of popping up stale; achievements jump the queue; the Global First Discovery banner and toasts/achievements are mutually exclusive — one thing at the top at a time
- Chapter goal wording fixed: "Still aiming for…" when the goal hasn't changed, "Closer goal first…" when it switches, and the goal bar notes which goal isn't craftable yet
- Element descriptions overhauled: English descriptions that named other elements are rewritten self-contained, so masking no longer shatters sentences (CO₂, Black Hole, Magnetic Field…); early-game template descriptions are now unique; the other 7 languages got the same sweep; quote spacing, plurals (1 check-ins), and lowercase element names fixed
- Bench spawns avoid overlap and the kitty window via grid search; auto-tidy respects the kitty zone too; kitty window and bubble are smaller
- In Recent sort, newly unlocked elements scroll into view so the NEW badge isn't off-screen
- Bench counter labeled: "14 ON BENCH · 12 kinds" — the second number is distinct kinds
- Failed click-combines leave no duplicate token behind
- Selection is unmistakable (bold outline + ✓ badge) and the hint text explains tap-again / tap-empty to cancel; empty-bench copy now says tap or drag
- Hint panel is smaller and translucent, covering less of the bench
- Everything else unchanged: 371 base elements / 490 recipes + free 30-element kitty chapter (401 by default) + 7-element Myth Prologue; old saves compatible
