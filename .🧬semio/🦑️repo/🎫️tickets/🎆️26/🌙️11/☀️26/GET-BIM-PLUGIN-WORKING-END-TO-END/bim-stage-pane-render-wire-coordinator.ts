import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-retry-integration");
const output = join(generated, "bim-pane-render-wire-coordinator-stage");
const parent = "9d5b7c4f74d5b374f642564837c10d921ca298a053215aa885cffc325056696f";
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

async function edit(suffix: string, transform: (source: string) => string) {
  const match = review.changes.filter(row => row.path.endsWith(suffix));
  assert.equal(match.length, 1, suffix);
  const row = match[0]!;
  assert.equal(row.stage, "host");
  const source = await readFile(join(base, row.after), "utf8");
  assert.equal(sha(source), row.after);
  const next = transform(source);
  new Bun.Transpiler({ loader: "ts" }).transformSync(next);
  const after = sha(next);
  changes.push({ ...row, before: row.after, after });
  objects.set(after, next);
}

const proofPin = "fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575";
const proof = await readFile(join(generated, "bim-pane-render-proof-stage", "review.json"));
assert.equal(sha(proof), proofPin);
const decoder = JSON.parse(proof.toString()).changes.find((row: Row) => row.path.endsWith("/pane-render-proof.ts"))!;
assert.ok(decoder && !review.changes.some(row => row.path === decoder.path));
const decoderText = await readFile(join(generated, "bim-pane-render-proof-stage", decoder.after), "utf8");
assert.equal(sha(decoderText), decoder.after);
new Bun.Transpiler({ loader: "ts" }).transformSync(decoderText);
changes.push(decoder);
objects.set(decoder.after, decoderText);

await edit("/🖼️surface-rendering/🟦️.ts", source => {
  source = replace(source, 'import type { PaneRefreshPatchObserver }', 'import { readPaneRenderOutcome } from "./pane-render-proof.ts";\nimport type { PaneRefreshPatchObserver }');
  source = replace(source, `    render: (window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,
    readFresh: (terminal: BrowserActorChildValue) => PostEpochFreshRender | null,`,
    `    refreshId: bigint,
    render: (request: BrowserActorChildValue, window: BrowserActorChildValue, assertCurrent: () => void) => Promise<BrowserActorChildValue>,`);
  source = replace(source, '    if (!MOUNT_AUTHORITY_ENABLED || !token || typeof token !== "object" ||', '    if (!MOUNT_AUTHORITY_ENABLED || !token || typeof token !== "object" || typeof refreshId !== "bigint" ||\n        refreshId < 1n || refreshId > 0xffffffffffffffffn ||');
  source = replace(source, '    this.activeRefreshes.add(token);\n    let outcome:', `    this.activeRefreshes.add(token);
    const request = Object.freeze({ lifetime: owner.lifetime, transitionSequence: BigInt(owner.mount.sequence),
      paneEpoch: owner.paneEpoch, refreshId, windowId: owner.mount.windowId, windowKindId: owner.mount.kind });
    let outcome:`);
  source = replace(source, '      }, render, {', '      }, (window, current) => render(request, window, current), {');
  return replace(source, '        settled: terminal => { outcome = readFresh(terminal); },', `        settled: terminal => {
          const observation = readPaneRenderOutcome(terminal, owner, refreshId);
          outcome = observation?.kind === "fresh" ? observation : null;
        },`);
});

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
