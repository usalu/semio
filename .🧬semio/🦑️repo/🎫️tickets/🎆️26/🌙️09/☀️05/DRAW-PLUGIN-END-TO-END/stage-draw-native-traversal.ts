/** 🧰️ Preserves the verified package inputs that native staging cannot traverse while live directory modes churn. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { restoreDrawTraversal } from "./watch-draw-source-permissions";

const [stagePath, heldPath] = Bun.argv.slice(2);
assert(stagePath && heldPath);
const stage = resolve(stagePath);
const held = resolve(heldPath);
const manifestPath = join(stage, "stage.json");
const manifestSource = await readFile(manifestPath, "utf8");
const manifest = JSON.parse(manifestSource) as { bases: Record<string, string> };
const tree = join(stage, "tree");
const fileEntries = [
  ["◻️2d", "Cargo.toml"],
  ["🖼️canvas", "Cargo.toml"],
  ["🔲️pixels", "Cargo.toml"],
  ["🔲️pixels", "🦀️.rs"],
];
const hash = (bytes: Uint8Array) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");

await restoreDrawTraversal();
const entries = await Promise.all(fileEntries.map(async ([module, name]) => {
  const relativePath = join("🧰️framework/🔨️modules", module!, "📦️packages/🦀️rust", name!);
  const target = join(tree, relativePath);
  const [live, original, existing] = await Promise.all([
    readFile(relativePath), readFile(join(held, relativePath)), readFile(target).catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
      return undefined;
    }),
  ]);
  assert.equal(hash(live), hash(original), relativePath);
  assert(existing === undefined || hash(existing) === hash(original), target);
  assert(manifest.bases[relativePath] === undefined || manifest.bases[relativePath] === hash(live), relativePath);
  return { relativePath, target, original, existing };
}));
assert.equal(await readFile(manifestPath, "utf8"), manifestSource);
for (const { relativePath, target, original, existing } of entries) {
  manifest.bases[relativePath] = hash(original);
  if (existing === undefined) {
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, original, { flag: "wx" });
  }
}
assert.equal(await readFile(manifestPath, "utf8"), manifestSource);
await writeFile(manifestPath, JSON.stringify(manifest, null, 2) + "\n");
console.log(JSON.stringify({ stagedInputs: entries.length, stage: relative(process.cwd(), stage) }));
