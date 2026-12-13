// Cross-platform sync used by `npm run sync` (and automatically by
// `npm run dev` / `npm run build`): copy the repo-root index.html into
// desktop/dist/, which Tauri bundles via build.frontendDist = ../dist.
// sync.sh / sync.ps1 do the same thing without Node.
import { copyFileSync, mkdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const desktopDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const src = join(desktopDir, "..", "index.html");
const destDir = join(desktopDir, "dist");
const dest = join(destDir, "index.html");

mkdirSync(destDir, { recursive: true });
copyFileSync(src, dest);
console.log(`synced: ${src} -> ${dest} (${statSync(dest).size} bytes)`);
