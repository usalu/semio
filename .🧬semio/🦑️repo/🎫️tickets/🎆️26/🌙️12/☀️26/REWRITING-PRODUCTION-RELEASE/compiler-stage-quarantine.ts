import { constants } from "node:fs";
import { copyFile, lstat, mkdir, readFile, readdir, rename, rm, statfs } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const workspace = process.cwd();
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const optimize = process.argv[3] === "optimize";
const stageName = optimize ? "optimize" : "transpile";
const stage = join(root, "components/stages", stageName);
const backup = resolve(process.argv[2] ?? "");
const stageSource = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
const { fileSha256V1, stageKeyDigestV1 } = await import(stageSource);
const keys = optimize ? ["d1062947dff6e84792ab3fd7d11b4f1a6c508935b9e8ad7d1566cfda27502eb4"] : [
  "0a895cc801f5f912dfcb64923ec4f5eae96dc97c7a713acd9ab3a208a96fbbd3",
  "3a79b60b135ce58393fde7ae35f588ac01d828143e7859108dedcfc3d4ad4909",
];
if (!process.argv[2] || backup.startsWith(root + "/")) throw Error("Separate generated backup directory required");
const target = (optimize ? 4.27 : 4.0625) * 2 ** 30;
const available = async () => {
  const stat = await statfs(root);
  return stat.bavail * stat.bsize;
};
const manifestName = "🧾️entry.json";
async function paths(root: string, prefix = ""): Promise<string[]> {
  const result: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const name = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isDirectory()) result.push(...await paths(root, name));
    else if (entry.isFile()) result.push(name);
    else throw Error(`Unexpected cache entry type for ${name}`);
  }
  return result.sort();
}

const initial = await available();
const evacuated: { key: string; slot: string; logicalBytes: number; remaining: number }[] = [];
for (const [index, key] of keys.entries()) {
  if (await available() >= target) break;
  const source = join(stage, key), slot = join(backup, optimize ? "optimizer" : String(index)), hidden = join(stage, ".retire-" + key);
  const stat = await lstat(source);
  if (!stat.isDirectory() || stat.mtimeMs > Date.now() - (optimize ? 2 : 7) * 86400000) throw Error("Expected an old completed stage cache");
  const marker = await readFile(join(source, manifestName));
  const entry = JSON.parse(new TextDecoder().decode(marker));
  if (entry.version !== 1 || entry.key.stage !== stageName || entry.digest !== key ||
      stageKeyDigestV1(entry.key) !== key || !Array.isArray(entry.files) ||
      !entry.files.some(file => file.path === (optimize ? "core.wasm" : "semio_hub_gis_component.core.wasm"))) {
    throw Error("Exact archived compiler stage cache entry required");
  }
  const inventory = [...entry.files.map(file => file.path), manifestName].sort();
  if (JSON.stringify(await paths(source)) !== JSON.stringify(inventory)) throw Error("Cache inventory differs from manifest");
  await mkdir(slot, { recursive: false });
  for (const name of inventory) {
    const stored = join(source, name), saved = join(slot, name);
    if (!saved.startsWith(slot + "/") || !stored.startsWith(source + "/")) throw Error("Cache path escaped its root");
    await mkdir(dirname(saved), { recursive: true });
    await copyFile(stored, saved, constants.COPYFILE_EXCL);
    const file = entry.files.find(file => file.path === name);
    if (file ? (await lstat(saved)).size !== file.bytes || await fileSha256V1(saved) !== file.sha256
             : !(await readFile(saved)).equals(marker)) throw Error(`Invalid backup for ${name}`);
  }
  const after = await lstat(source);
  if (after.dev !== stat.dev || after.ino !== stat.ino || after.mtimeMs !== stat.mtimeMs ||
      !(await readFile(join(source, manifestName))).equals(marker)) throw Error("Cache entry changed during backup");
  await rename(source, hidden);
  await rm(hidden, { recursive: true });
  evacuated.push({ key, slot, logicalBytes: entry.files.reduce((sum, file) => sum + file.bytes, 0), remaining: await available() });
  console.log(JSON.stringify(evacuated.at(-1)));
}
console.log(JSON.stringify({ initial, final: await available(), evacuated }));
