/** Facts of the large clips of an asset: bun clip-facts.ts <asset> [maxFrames]  one JSON line per clip over 3000 frames: frames, duration, fps, bytes of every file the clip alone makes (FBX at scale 1:100 in light-solid, the clip model JSON, the default pose GLB), and how many keys of the FBX curves are redundant (greedy reduction: a key is dropped when linear interpolation of the kept neighbours gives its value within 1e-6 of the track's largest magnitude, and again at 1e-4) */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { type BatchManifest, exportModels } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
import { loadFbx } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";

const id = process.argv[2]!;
const maxFrames = Number(process.argv[3] ?? 40000);
const { asset } = await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === id)!);
const reduce = (times: ArrayLike<number>, values: ArrayLike<number>, stride: number, tolerance: number): number => {
  const n = times.length;
  if (n <= 2) return 0;
  const scale = Math.max(1, ...Array.from(values as ArrayLike<number>, Math.abs));
  const limit = tolerance * scale;
  let kept = 1, last = 0, dropped = 0;
  for (let i = 1; i < n - 1; i++) {
    const t = (times[i]! - times[last]!) / (times[i + 1]! - times[last]!);
    let ok = true;
    for (let k = 0; k < stride && ok; k++) ok = Math.abs(values[i * stride + k]! - (values[last * stride + k]! + t * (values[(i + 1) * stride + k]! - values[last * stride + k]!))) <= limit;
    if (ok) dropped++; else { last = i; kept++; }
  }
  return dropped;
};
for (const clip of asset.clips) {
  const frames = Math.round(clip.durationS * (clip.fps ?? 15)) + 1;
  const fps = clip.fps ?? NaN;
  if (frames <= 3000 || frames > maxFrames) { if (frames > maxFrames) console.log(JSON.stringify({ asset: id, clip: clip.id, frames, durationS: clip.durationS, fps, skipped: "over maxFrames" })); continue; }
  const dir = mkdtempSync(join(tmpdir(), "staffage-models-clipfacts-"));
  try {
    await exportModels({ style: "realistic", out: dir, assets: [id], views: ["light-solid"], scales: [100], clips: [clip.id], poses: [] });
    const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8")) as BatchManifest;
    const files = manifest.files.filter((f) => f.kind !== "zip" && (f.subject !== "clip" || f.item === clip.id)).map((f) => ({ file: f.file.slice(id.length + 1), kind: f.kind, bytes: f.bytes }));
    const fbx = manifest.files.find((f) => f.kind === "fbx")!;
    const root = loadFbx(new Uint8Array(readFileSync(join(dir, fbx.file))));
    let keys = 0, tracks = 0, d6 = 0, d4 = 0;
    for (const track of root.animations[0].tracks) {
      const stride = track.getValueSize();
      keys += track.times.length * stride;
      tracks += 1;
      d6 += reduce(track.times, track.values, stride, 1e-6) * stride;
      d4 += reduce(track.times, track.values, stride, 1e-4) * stride;
    }
    console.log(JSON.stringify({ asset: id, clip: clip.id, frames, durationS: clip.durationS, fps, files, fbxBytes: fbx.bytes, bytesPerFrame: Math.round(fbx.bytes / frames), tracks, keyValues: keys, redundant1e6: d6, redundant1e4: d4 }));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
process.exit(0);
