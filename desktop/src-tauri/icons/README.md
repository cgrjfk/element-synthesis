# icons/

Tauri bundle 图标放这里，由 `tauri icon` 从一张 1024×1024 源图生成，
`tauri.conf.json` 的 `bundle.icon` 引用以下文件：

- `32x32.png`
- `128x128.png`
- `128x128@2x.png`
- `icon.icns`（macOS）
- `icon.ico`（Windows）

生成方法（在 `desktop/` 下）：

```bash
# 准备 desktop/app-icon.png（1024×1024）；没美术图先用占位图：
npm run icon:placeholder
npx tauri icon app-icon.png
```

生成后把本目录下的图标文件提交进仓库。
CI 在图标缺失时会自动生成占位图标构建，但正式发布前请换成正式美术图。
详见 `../../README.md` 的「图标」一节。
