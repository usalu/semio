import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const output = join(generated, "bim-pane-render-proof-stage");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const workerPin = "e0f6f80a8d59dd847cd59d01c1f06136aeed36f8e2b11ad4fbad392bb168970b";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const sourceBytes = await readFile(join(generated, "bim-candidate-source-1625.json"));
const workerBytes = await readFile(join(generated, "schedule-outline-disabled-challenge-retry", "review.json"));
assert.equal(sha(sourceBytes), sourcePin);
assert.equal(sha(workerBytes), workerPin);
const source = JSON.parse(sourceBytes.toString()), worker = JSON.parse(workerBytes.toString());
const rows = new Map<string, { before: string | null; content: string }>();
const schema = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/";
const reactorPath = schema + "📜️reactor.wit";
const reactor = await readFile(join(source.root, reactorPath), "utf8");
const reactorBefore = "d5c902bcbf3876ff2058261bdd02462329beed361dd041aa458b12a0e14ec214";
assert.equal(sha(reactor), reactorBefore);
const use = "  use instance-lifetime.{lifetime, receipt, ui-patch-receipt};";
const slot = "    ui-patch-receipt: option<ui-patch-receipt>,";
for (const anchor of [use, slot]) assert.equal(reactor.split(anchor).length, 2);
rows.set(reactorPath, { before: reactorBefore, content: reactor
  .replace(use, use + "\n  use pane-render-proof.{pane-render-outcome};")
  .replace(slot, slot + "\n    pane-render-outcome: option<pane-render-outcome>,") });
rows.set(schema + "📜️pane-render-proof.wit", { before: null, content: await readFile(join(ticket, "bim-pane-render-proof.wit"), "utf8") });
const surface = worker.changes.find((row: { path: string }) => row.path.endsWith("/🧷️actor-reservation/🖼️surface-rendering/🟦️.ts"));
assert.ok(surface);
const codecPath = surface.path.replace(/🟦️\.ts$/u, "pane-render-proof.ts");
const codec = await readFile(join(ticket, "bim-pane-render-proof.ts"), "utf8");
new Bun.Transpiler({ loader: "ts" }).transformSync(codec);
rows.set(codecPath, { before: null, content: codec });

await mkdir(output);
const changes = [];
for (const [path, { before, content }] of rows) {
  const after = sha(content);
  await writeFile(join(output, after), content, { flag: "wx" });
  changes.push({ path, before, after, source: "object", stage: "host" });
}
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", sourcePin, workerPin, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), review, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(review), paths: changes.length, sourcePin, workerPin }));
