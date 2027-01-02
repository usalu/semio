import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-jco-proof");
const output = join(generated, "bim-pane-proof-carriers-stage");
const parent = "07777e2a148c5eadd592ec0da43b90dc1f37beef0a1d7ba6d3d4310ea9f2d635";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const receipt = await readFile(join(base, "review.json"));
assert.equal(sha(receipt), parent);
type Row = { path: string; before: string; after: string; stage: string; source: string };
const review = JSON.parse(receipt.toString()) as { schema: string; changes: Row[] };
const changes: Row[] = [];
const objects = new Map<string, string>();

function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length, 2, before);
  return source.replace(before, after);
}

const anchor = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(anchor), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const sourceRoot = JSON.parse(anchor.toString()).root;
async function editBase(path: string, pin: string, transform: (source: string) => string) {
  assert.ok(!review.changes.some(row => row.path === path));
  const source = await readFile(join(sourceRoot, path), "utf8");
  assert.equal(sha(source), pin, path);
  const updated = transform(source);
  new Bun.Transpiler({ loader: "ts" }).transformSync(updated);
  const after = sha(updated);
  changes.push({ path, before: pin, after, source: "object", stage: "host" });
  objects.set(after, updated);
}
const actor = "🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/";
const browser = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/";
const patchGuard = "  if (result.uiPatchReceipt !== undefined && result.uiPatchReceipt !== null) return false;";
const keepProof = (source: string) => replace(source, patchGuard, patchGuard + "\n  if (result.paneRenderOutcome !== undefined && result.paneRenderOutcome !== null) return false;");
await editBase(browser + "🧵️shard-worker-source/🚦️request-beats-and-drive-pacing/🟦️.ts",
  "c2099ad862875c2084e5e9148487a3c53950d88d696575c03451c797dda0a852", keepProof);
await editBase(actor + "🚚️more-work-drive/🟦️.ts", "2bedaa1a6d7652a111e722b9ab7f8ced07989e6d4ec0962e4606c27114fddda9",
  source => replace(keepProof(source), "  readonly uiPatchReceipt?: unknown;", "  readonly uiPatchReceipt?: unknown;\n  readonly paneRenderOutcome?: unknown;"));
await editBase(actor + "🔖️turn-result/🟦️.ts", "628934925d98f90ea9f04be28dbc8e890d69a2a6b6fd9610d3cfe6dda3edae37", source =>
  replace(replace(source, "  readonly uiPatchReceipt?: Uint8Array;", "  readonly uiPatchReceipt?: Uint8Array;\n  readonly paneRenderOutcome?: unknown;"),
    "    uiPatchReceipt: uiPatchReceipt ?? undefined,", "    uiPatchReceipt: uiPatchReceipt ?? undefined,\n    paneRenderOutcome: record.paneRenderOutcome ?? undefined,"));

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
