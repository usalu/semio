import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname,"🗑️generated");
const roster = join(generated,"bim-mount-roster-wire-stage");
const paint = join(generated,"bim-mount-paint-stage");
const rosterPin = "41eb1b7c72a4f1fbe5e3fd8ada72fc84b7eaba3c7fa4f8d024594a58491d3184";
const paintPin = "1afb5d88157e7416ace77836c62b2499ebebe2c5b9fd46f322d6973fe493df99";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const rosterBytes = await readFile(join(roster,"review.json"));
const paintBytes = await readFile(join(paint,"review.json"));
assert.equal(sha(rosterBytes),rosterPin);
assert.equal(sha(paintBytes),paintPin);
const state = JSON.parse(rosterBytes.toString()).changes.find((row: {path:string}) => row.path.endsWith("🧷️actor-reservation/🗃️state/🟦️.ts"));
assert.ok(state);
const before = await readFile(join(roster,state.after));
assert.equal(sha(before),state.after);
const source = before.toString();
const anchor = "  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {";
assert.equal(source.split(anchor).length,2);
const patched = source.replace(anchor,`  mountPaintReceiver(): MountReceiver | null {
    const child = this.mountOwnerChild;
    return child !== null && this.ownsCurrentChild(child) ? this.mountReceiver : null;
  }

${anchor}`);
new Bun.Transpiler({loader:"ts"}).transformSync(patched);
const after = sha(patched);
const output = join(generated,"bim-mount-paint-owner-stage");
await mkdir(output,{recursive:true});
await writeFile(join(output,after),patched);
const receipt = JSON.stringify({schema:"semio.bim.source-layer-review/v1",
  changes:[{path:state.path,before:state.after,after,source:"object",stage:"host"}],rosterPin,paintPin},null,2) + "\n";
await writeFile(join(output,"review.json"),receipt);
console.log(JSON.stringify({reviewSha256:sha(receipt),paths:1}));
