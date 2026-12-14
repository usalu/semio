/** Verdict of the model-catalog case for one asset, exactly the steps of the case, as canonical JSON: bun verdict.ts <asset-id> <out.json> [broken] */
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { VIEWS, type View } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
import { type BatchManifest, exportModels, plannedNames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
import { exportIssues, modelFormats, volumeIssues } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volume/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { auditFiles, auditGeometry } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";

const [id, out, mode] = process.argv.slice(2) as [string, string, string | undefined];
let catalog = DEFAULT_CATALOG_ROOT;
let temporary: string | undefined;
if (mode === "broken") {
  temporary = mkdtempSync(join(tmpdir(), "staffage-broken-catalog-"));
  const real = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
  const manifest = JSON.parse(readFileSync(join(DEFAULT_CATALOG_ROOT, "🔣️.json"), "utf8"));
  manifest.categories = manifest.categories.filter((c: { folder: string }) => c.folder === real.categoryFolder);
  writeFileSync(join(temporary, "🔣️.json"), JSON.stringify(manifest));
  cpSync(join(DEFAULT_CATALOG_ROOT, "🌤️environments"), join(temporary, "🌤️environments"), { recursive: true });
  mkdirSync(join(temporary, real.categoryFolder, id), { recursive: true });
  const document = JSON.parse(readFileSync(real.path, "utf8"));
  document.asset.dimensions.heightM *= 1.4;
  writeFileSync(join(temporary, real.categoryFolder, id, "🔣️.json"), JSON.stringify(document));
  catalog = temporary;
}
const entry = (await assetPathsFromFiles(catalog)).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const FBX: View[] = ["light-solid", "thermal", "forces"];
const started = performance.now();
const issues = { volume: volumeIssues(asset).map((i) => `${i.code} ${i.path}`), exports: exportIssues(asset).map((i) => `${i.code} ${i.path}`), formats: modelFormats(asset).filter((f) => !asset.exports.includes(f as never)) };
const geometry = await auditGeometry(asset);
const directory = mkdtempSync(join(tmpdir(), "staffage-models-"));
try {
  await exportModels({ style: "realistic", out: directory, assets: [asset.id], catalog, views: FBX });
  const manifest = JSON.parse(readFileSync(join(directory, "manifest.json"), "utf8")) as BatchManifest;
  const files = await auditFiles(asset, manifest.files, (file) => new Uint8Array(readFileSync(join(directory, file))), plannedNames(asset, { style: "realistic", views: FBX }));
  const findings = [...geometry.findings, ...files.findings].map((f) => `${f.check} ${f.item}: ${f.message}`);
  const verdict = { id, issues, findings, geometry: { facts: geometry.facts, solids: geometry.solids }, files, bounds: files.bounds, manifest: manifest.files.map((f) => [f.file, f.bytes, f.sha256, f.triangles]), settings: { ...manifest.settings, producer: "-" } };
  const text = JSON.stringify(verdict, null, 1);
  writeFileSync(out, text + "\n");
  console.log(JSON.stringify({ id, mode: mode ?? "real", seconds: Number(((performance.now() - started) / 1000).toFixed(1)), findings: findings.length, first: findings.slice(0, 3), sha256: createHash("sha256").update(text).digest("hex").slice(0, 16) }));
} finally {
  rmSync(directory, { recursive: true, force: true });
  if (temporary !== undefined) rmSync(temporary, { recursive: true, force: true });
}
