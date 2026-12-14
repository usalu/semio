/** Timer profile of one asset of the model-catalog case: bun profile.ts <asset-id> */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { VIEWS, type View } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { exportModels, plannedNames, type BatchManifest } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { auditFiles, auditGeometry } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";

const id = process.argv[2]!;
const lap = async <T>(label: string, f: () => Promise<T> | T): Promise<T> => {
  const t = performance.now();
  const r = await f();
  console.log(`${label.padEnd(14)} ${((performance.now() - t) / 1000).toFixed(2)} s`);
  return r;
};
const entries = await lap("entries", () => assetPathsFromFiles());
const entry = entries.find((e) => e.folder === id)!;
const { asset } = await lap("read", () => readStreamedAsset(entry));
const geometry = await lap("auditGeometry", () => auditGeometry(asset));
const FBX: View[] = ["light-solid", "thermal", "forces"];
const directory = mkdtempSync(join(tmpdir(), "staffage-models-"));
try {
  await lap("exportModels", () => exportModels({ style: "realistic", out: directory, assets: [asset.id], views: FBX }));
  const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
  const files = await lap("auditFiles", () => auditFiles(asset, manifest.files, (file) => new Uint8Array(readFileSync(join(directory, file))), plannedNames(asset, { style: "realistic", views: FBX })));
  console.log(JSON.stringify({ id, findings: [...geometry.findings, ...files.findings].length, poses: files.poses.length, clips: files.clips.length, models: files.models, bytes: files.bytes, geomSolids: geometry.facts.solids }));
} finally {
  rmSync(directory, { recursive: true, force: true });
}
