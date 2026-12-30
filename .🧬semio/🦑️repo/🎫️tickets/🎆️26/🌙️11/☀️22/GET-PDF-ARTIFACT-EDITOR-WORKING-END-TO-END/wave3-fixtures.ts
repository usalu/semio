import { createRequire } from "node:module";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, root } from "./journey-kit.ts";

/** 🧫️ Fixtures of the persistence, removal and wave-3 sweeps: photographs written with sharp (coloured quadrants under noise), documents by `wave3-oracle.py`.
 * @see ./wave3-oracle.py */
export const folder = join(fixtures, "wave3");
export const photos = { large: join(folder, "large.jpg"), cmyk: join(folder, "cmyk.jpg"), exif: join(folder, "exif.jpg"), huge: join(folder, "huge.png"), alpha: join(folder, "alpha.png"), quadrants: join(folder, "quadrants.jpg"), second: join(folder, "second.jpg") };
const sharp = createRequire(join(root, "package.json"))("sharp") as typeof import("sharp");
const QUADRANTS = [[220, 30, 30], [30, 180, 30], [30, 30, 220], [230, 210, 30]] as const;

/** 🎲️ Quadrants red, green, blue, yellow (row by row) with a seeded noise of `spread` around each colour. */
function picture(width: number, height: number, spread: number, channels: 3 | 4 = 3) {
  const data = Buffer.alloc(width * height * channels);
  let seed = 1;
  for (let y = 0, at = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const color = QUADRANTS[(y < height / 2 ? 0 : 2) + (x < width / 2 ? 0 : 1)]!;
    for (let channel = 0; channel < 3; channel++) {
      seed = (seed * 48271) % 2147483647;
      data[at++] = Math.max(0, Math.min(255, color[channel]! + (spread ? (seed % (2 * spread)) - spread : 0)));
    }
    if (channels === 4) data[at++] = x < width / 2 ? 255 : 0;
  }
  return sharp(data, { raw: { width, height, channels } });
}

export async function build() {
  if (!await Bun.file(photos.large).exists()) {
    await Bun.write(photos.quadrants, await picture(600, 600, 0).jpeg({ quality: 92 }).toBuffer());
    await Bun.write(photos.second, await picture(400, 400, 30).jpeg({ quality: 80 }).toBuffer());
    await Bun.write(photos.cmyk, await picture(1200, 900, 10).toColourspace("cmyk").jpeg({ quality: 90 }).toBuffer());
    await Bun.write(photos.exif, await picture(1600, 1200, 10).jpeg({ quality: 90 }).withMetadata({ orientation: 6 }).toBuffer());
    await Bun.write(photos.huge, await picture(5000, 4000, 0).png().toBuffer());
    await Bun.write(photos.alpha, await picture(800, 600, 0, 4).png().toBuffer());
    let large: Buffer = Buffer.alloc(0);
    for (let spread = 90; spread > 4; spread -= 6) {
      large = await picture(3000, 2600, spread).jpeg({ quality: 92, chromaSubsampling: "4:4:4" }).toBuffer();
      if (large.byteLength <= 7_500_000) break;
    }
    if (large.byteLength < 6_000_000 || large.byteLength > 7_500_000) throw new Error(`large.jpg is ${large.byteLength} bytes, wanted about 7 MB`);
    await Bun.write(photos.large, large);
  }
  const documents = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔏️signature/🧪️tests/🧫️fixtures/📄️documents.json");
  const made = oracle("fixtures", folder, documents);
  if (!made.ok) throw new Error(`fixtures failed: ${made.output}`);
}

export const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "wave3-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.slice(-1200) }; };
