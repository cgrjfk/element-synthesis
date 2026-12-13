// Generate a placeholder 1024x1024 app icon (dark background, gold nucleus,
// teal electron orbits) as a PNG, using only Node built-ins.
// This exists so CI / first local build works before real artwork is ready.
// Replace it with real art: put a 1024x1024 PNG at desktop/app-icon.png and
// run `npx tauri icon app-icon.png` (see desktop/README.md), then commit
// the generated files under src-tauri/icons/.
//
// Usage: node scripts/make-placeholder-icon.mjs [output.png]
//        (default output: desktop/app-icon.png)
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";

const SIZE = 1024;
const out =
  process.argv[2] ??
  join(dirname(fileURLToPath(import.meta.url)), "..", "app-icon.png");

// --- tiny PNG encoder (RGBA, filter 0) ------------------------------------
const crcTable = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
function crc32(buf) {
  let c = 0xffffffff;
  for (const byte of buf) c = crcTable[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}
function encodePng(width, height, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // color type RGBA
  const raw = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) {
    raw[y * (width * 4 + 1)] = 0; // filter: none
    rgba.copy(raw, y * (width * 4 + 1) + 1, y * width * 4, (y + 1) * width * 4);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

// --- draw ------------------------------------------------------------------
const rgba = Buffer.alloc(SIZE * SIZE * 4);
const cx = SIZE / 2;
const cy = SIZE / 2;
const mix = (a, b, t) => a + (b - a) * t;

for (let y = 0; y < SIZE; y++) {
  for (let x = 0; x < SIZE; x++) {
    const dx = x - cx;
    const dy = y - cy;
    const dist = Math.hypot(dx, dy);

    // Background: radial gradient, deep-space navy.
    const t = Math.min(1, dist / (SIZE * 0.72));
    let r = mix(0x1b, 0x06, t);
    let g = mix(0x2a, 0x09, t);
    let b = mix(0x4d, 0x13, t);

    // Electron orbits: three rotated ellipses.
    for (const deg of [0, 60, 120]) {
      const rad = (deg * Math.PI) / 180;
      const cos = Math.cos(rad);
      const sin = Math.sin(rad);
      const ex = dx * cos + dy * sin;
      const ey = -dx * sin + dy * cos;
      const q = Math.sqrt((ex / 390) ** 2 + (ey / 155) ** 2);
      if (Math.abs(q - 1) < 0.035) {
        r = 0x6f; g = 0xc3; b = 0xcf; // teal, matches --base in index.html
      }
    }

    // Nucleus: gold disc with a lighter core.
    if (dist < 150) {
      const core = dist < 95;
      r = core ? 0xf2 : 0xe9;
      g = core ? 0xd4 : 0xbc;
      b = core ? 0x8a : 0x5f; // gold, matches --accent in index.html
    }

    const i = (y * SIZE + x) * 4;
    rgba[i] = r;
    rgba[i + 1] = g;
    rgba[i + 2] = b;
    rgba[i + 3] = 0xff;
  }
}

writeFileSync(out, encodePng(SIZE, SIZE, rgba));
console.log(`placeholder icon written: ${out} (${SIZE}x${SIZE})`);
console.log("next: npx tauri icon app-icon.png   # generates src-tauri/icons/*");
