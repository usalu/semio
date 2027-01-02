import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const refresh = process.argv[2] === "--refresh-input";
assert.ok(process.argv.length === 2 || refresh && process.argv.length === 3);
const output = join(generated, refresh ? "bim-pane-native-refresh-reviewed-candidate" : "bim-pane-native-actor-candidate");
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const source = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(source), sourcePin);
const root = JSON.parse(source.toString()).root;
const layerSchema = "semio.bim.source-layer-review/v1";
type Row = { path: string; before: string | null; after: string; source: "object"; stage: "host" };
const layers = [
  ["bim-pane-render-proof-stage", "fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575"],
  ["bim-pane-native-turn-reviewed-stage", "2bf7ac5e8115ac964a607dd75f243be3d0fea5a438ec99ea6d213c20ba9fffe1"],
  ["bim-pane-actor-pack-reviewed-stage", "5eb7787bc25eca464108b992138fa4f8b5cde80f90a4c6b2b4c882b77db7716d"],
  ...(refresh ? [["bim-pane-native-refresh-input-reviewed-stage", "64224227de5b39fba0de93f0b2d4960d287bf835f10fc043c912580877741d91"]] as const : []),
] as const;
const replaced = "🧰️framework/🔨️modules/🎠️kernel/📤️return/pane-render.rs";
const paths = new Map<string, Row>();
const objects = new Map<string, Buffer>();
async function preimage(path: string) {
  try { return sha(await readFile(join(root, path))); }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}
for (const [layer, pin] of layers) {
  const dir = join(generated, layer);
  const bytes = await readFile(join(dir, "review.json"));
  assert.equal(sha(bytes), pin, layer);
  const review = JSON.parse(bytes.toString()) as {
    schema: string; sourcePin?: string; proofPin?: string; nativePin?: string; replacedStandaloneObject?: string; changes: Row[];
  };
  assert.equal(review.schema, layerSchema);
  assert.equal(review.sourcePin, sourcePin);
  if (layer === layers[1][0]) assert.equal(review.proofPin, layers[0][1]);
  if (layer === layers[2][0]) {
    assert.equal(review.nativePin, layers[1][1]);
    assert.equal(review.replacedStandaloneObject, replaced);
  }
  if (layer === "bim-pane-native-refresh-input-reviewed-stage")
    assert.equal(review.nativePin, "c39cd7f151d3d564eb9c6c108d20753f63e998d151f6f4c795ff03a3bdfe8b13");
  for (const row of review.changes) {
    assert.ok(row.source === "object" && row.stage === "host" && !row.path.split("/").some(part => !part || part === "." || part === ".."));
    const previous = paths.get(row.path);
    assert.equal(row.before, previous ? previous.after : await preimage(row.path), row.path);
    const object = await readFile(join(dir, row.after));
    assert.equal(sha(object), row.after, row.path);
    if (row.path.endsWith("/pane-render-proof.ts") || row.path === replaced) continue;
    paths.set(row.path, previous ? { ...row, before: previous.before } : row);
    objects.set(row.after, object);
  }
}
assert.ok(!paths.has(replaced));
const model = [...paths.values()].find(row => row.path.endsWith("🎭️actor/🚪️lifetime/pane-render.rs"))!;
const kernel = [...paths.values()].find(row => row.path.endsWith("🎠️kernel/🦀️.rs") && row.path.includes("🔨️modules/🎠️kernel/") && !row.path.includes("📤️return"))!;
assert.ok(model && kernel);
assert.match(objects.get(kernel.after)!.toString(), /pub use semio_framework_actor::instance_lifetime::\{PaneRefreshRequest, PaneRenderOutcome/u);
await mkdir(output);
const rows = [...paths.values()].sort((a,b) => Buffer.compare(Buffer.from(a.path), Buffer.from(b.path)));
for (const hash of new Set(rows.map(row => row.after))) await writeFile(join(output, hash), objects.get(hash)!, { flag: "wx" });
const review = Buffer.from(JSON.stringify({ schema: layerSchema, sourcePin, changes: rows }, null, 2) + "\n");
await writeFile(join(output, "review.json"), review, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(review), paths: rows.length, sourcePin }));
