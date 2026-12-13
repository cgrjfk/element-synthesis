// Ensure the bundle icons referenced by src-tauri/tauri.conf.json exist
// before `tauri build` runs. The generated icon files are binary and are
// not committed to the repository, so a fresh checkout (e.g. CI) has only
// src-tauri/icons/README.md and the bundler fails on every platform with
// a missing-icon error. This script is chained in front of the `tauri`
// npm script (see package.json), so `npm run tauri build` self-heals:
// it generates the placeholder artwork if desktop/app-icon.png is absent,
// then runs `tauri icon` to produce the full icon set. When real artwork
// is committed (app-icon.png + generated icons), this becomes a no-op.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const desktopDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const iconsDir = join(desktopDir, "src-tauri", "icons");
const required = [
  "32x32.png",
  "128x128.png",
  "128x128@2x.png",
  "icon.icns",
  "icon.ico",
];

if (required.every((name) => existsSync(join(iconsDir, name)))) {
  console.log("ensure-icons: bundle icons present, skipping generation");
  process.exit(0);
}

function run(args, what) {
  const result = spawnSync(process.execPath, args, {
    cwd: desktopDir,
    stdio: "inherit",
  });
  if (result.status !== 0) {
    console.error(`ensure-icons: ${what} failed (exit ${result.status})`);
    process.exit(result.status ?? 1);
  }
}

const appIcon = join(desktopDir, "app-icon.png");
if (!existsSync(appIcon)) {
  console.log("ensure-icons: app-icon.png missing, generating placeholder");
  run([join(desktopDir, "scripts", "make-placeholder-icon.mjs")], "placeholder icon generation");
}

console.log("ensure-icons: generating bundle icons from app-icon.png");
run(
  [
    join(desktopDir, "node_modules", "@tauri-apps", "cli", "tauri.js"),
    "icon",
    "app-icon.png",
  ],
  "tauri icon",
);

const missing = required.filter((name) => !existsSync(join(iconsDir, name)));
if (missing.length > 0) {
  console.error(`ensure-icons: still missing after generation: ${missing.join(", ")}`);
  process.exit(1);
}
console.log("ensure-icons: bundle icons ready");
