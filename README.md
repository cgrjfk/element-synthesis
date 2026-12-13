# 元素合成：从氢到宇宙

一款 STEM 元素合成小游戏：从氢、氧、碳、能量出发，两两相撞合成，一路合到恒星、黑洞、生命、文明与星际文明。

A STEM element-crafting game: start with hydrogen, oxygen, carbon and energy, combine pairs, and discover your way to stars, black holes, life, civilization and beyond.

## 玩法 / How to play

- 拖动两个元素相撞（或依次点选）进行合成，新发现会加入元素库。
- Drag two elements together (or tap them in turn) to combine; new discoveries join your library.
- 371 种可发现物、483 条配方，含猫彩蛋线：猫 + 人类 = 主子，猫 + 水 = 金鱼危机，猫 + 烹饪 = 鸡肉肠。
- 371 discoveries and 483 recipes, including a cat easter-egg line: Cat + Human = Master, Cat + Water = Goldfish Crisis, Cat + Cooking = Chicken Sausage.

## 功能 / Features

- 8 种语言：简体中文、繁體中文、English、日本語、한국어、Español、Français、Deutsch
- 夜间模式（浅色 / 夜间 / 跟随系统）
- 任务链、每日挑战、限时冲刺、目标竞速、成就墙、统计页
- 研究点提示系统、元素详情页、已耗尽/终点标记
- 存档保存在浏览器 localStorage，支持存档码导出/导入，换设备不丢档
- 手机与桌面均可游玩，键盘快捷键：Esc 暂停、H 提示、Z 撤销、C 清空、B 图鉴

## 运行 / Run

直接用浏览器打开 `index.html` 即可游玩，无需构建、无需服务器。

Open `index.html` in any modern browser. No build step, no server required.

## 版本 / Version

v8.0

## Steam 上架准备 / Steam release preparation

- `desktop/`：Tauri 2.x 桌面打包工程（1280×800 窗口、存档文件方案见 `desktop/SAVE.md`），GitHub Actions 三平台矩阵构建见 `.github/workflows/build-desktop.yml`。
- `steam/`：成就定义表（37 个）、云存档配置、排行榜定义、Steam Deck 自查清单、Steamworks 后台填写指南。
- `store/`：商店页文案（中/英/日）、定价与标签建议、截图清单、预告片分镜、胶囊图尺寸清单。
- 状态：工程与文档已备齐；桌面包由 CI 云端构建，Steam 后台注册/交费/税务银行/提交审核需开发者本人操作（见 `steam/steamworks-guide.md`）。
