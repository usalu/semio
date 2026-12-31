/** 🖼️ Independently checks the controlled source images have distinct decoded pixels. */
import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import sharp from "sharp";

const repo = resolve(import.meta.dir, "../../../../../../..");
const sample = join(repo, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets");
const orbit = join(repo, "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🖼️assets");
test("all 36 controlled photo imports decode to different image pixels", async () => {
  const paths = [...Array.from({ length: 24 }, (_, i) => join(sample, "figure-" + String(i).padStart(2, "0") + ".jpg")),
    ...Array.from({ length: 12 }, (_, i) => join(orbit, "🎞️frame-" + String(i).padStart(2, "0") + ".png"))];
  const pixels = await Promise.all(paths.map(async path => createHash("sha256").update(await sharp(path).resize(64, 64, { fit: "fill" }).removeAlpha().toColourspace("srgb").raw().toBuffer()).digest("hex")));
  expect(new Set(pixels).size).toBe(36);
});
