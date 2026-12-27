import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [casesPath, option] = process.argv.slice(2);
assert.ok(casesPath);
assert.ok(["trigonometric-cardinals", "precomputed-angle-step"].includes(option));

let observed = false;
Bun.plugin({
  name: "diagnose-mesh-golden-cardinals",
  setup(builder) {
    builder.onLoad({filter: /\/🔲️convex\/🟦️\.ts$/u}, async ({path}) => {
      const current = await readFile(path, "utf8");
      let source = current
        .replace("if(index%q===0){const cardinal=CIRCLE_CARDINALS[index/q]!;return[radius*cardinal[0],radius*cardinal[1]];}", "")
        .replace(/^  if\(index===0\)return quadrant===0\?\[x,b\].*;\n/mu, "")
        .replace(/^  if\(index===q\)return quadrant===0\?\[a,y\].*;\n/mu, "");
      if(option === "precomputed-angle-step") source = source
        .replace("2*Math.PI*index/chords", "2*Math.PI/chords*index")
        .replace("Math.PI/2*(quadrant+index/q)", "Math.PI/2*quadrant+(Math.PI/2/q)*index");
      assert.notEqual(source, current);
      observed = true;
      return {contents: source, loader: "ts"};
    });
  },
});

const capture = resolve(import.meta.dirname, "mesh-writer-baseline.ts");
const write = process.stdout.write;
const chunks = [];
process.stdout.write = (value) => { chunks.push(value.toString()); return true; };
try { await import(pathToFileURL(capture).href); }
finally { process.stdout.write = write; }
assert.ok(observed, "Expected the shared convex sampler to be exercised");
const rows = JSON.parse(chunks.join("")).cases;
const expected = JSON.parse(await readFile(casesPath, "utf8")).cases;
for (const row of rows) {
  const match = expected.find(prior => prior.kind === row.kind && prior.reflected === row.reflected);
  console.log(`${row.kind} ${row.reflected ? "reflected" : "identity"} ${row.sha256 === match.sha256 ? "matches" : "differs"}`);
}
