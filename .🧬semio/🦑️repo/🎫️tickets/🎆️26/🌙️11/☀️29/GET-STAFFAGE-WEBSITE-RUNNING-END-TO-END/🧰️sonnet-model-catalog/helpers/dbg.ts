import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { exportModels } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
import { auditKeys } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🔑️keys/🟦️.ts";
const { asset } = await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === "used-washbasin-vanity")!);
const clipId = asset.clips[0]!.id;
const dir = mkdtempSync(join(tmpdir(), "staffage-models-dbg-"));
try {
  await exportModels({ style: "realistic", out: dir, assets: [asset.id], views: ["light-solid"], scales: [100], clips: [clipId], poses: [] });
  const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8"));
  const row = manifest.files.find((f: any) => f.kind === "model" && f.subject === "clip" && f.item === clipId);
  const doc = JSON.parse(readFileSync(join(dir, row.file), "utf8"));
  const a = doc.animations.find((x: any) => x.id === clipId);
  console.log(Object.keys(doc), Object.keys(a), JSON.stringify(a.tracks[0]).slice(0, 200), a.tracks.length, a.times.length);
  console.log(JSON.stringify(auditKeys(asset, clipId, doc)).slice(0, 400));
} catch (e) { console.log((e as Error).stack); } finally { rmSync(dir, { recursive: true, force: true }); }
process.exit(0);
