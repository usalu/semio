/** 🍎 Verifies IFC2X3 retained-label editing and an actual native download in system WebKit. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const runner = resolve(import.meta.dirname, "ifc-system-webkit-runner.mjs");
let source = readFileSync(runner, "utf8");
const once = (from: string, to: string) => {
  assert.equal(source.split(from).length, 2, from);
  source = source.replace(from, () => to);
};
once("./ifc-system-webkit-quantity-probe.js", "./ifc-held-label-webkit-probe.js");
const startFixture = source.indexOf("const fixture = await readFile(resolve(", source.indexOf('if (mode === "quantity")'));
const endFixture = source.indexOf('  files.set("proof-quantity.ifc"', startFixture);
assert.ok(startFixture > 0 && endFixture > startFixture);
const fixture = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
source = source.slice(0, startFixture) + "const fixture = await readFile(" + JSON.stringify(fixture) + ');\n  assert.equal(sha(fixture),"c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");\n' + source.slice(endFixture);
const start = source.indexOf('  child = spawn('), end = source.indexOf('    application.href', start);
assert.ok(start > 0 && end > start);
source = source.slice(0, start) + "  child = spawn(resolve(host), [\n" + source.slice(end);
once("  let admissionTail = ", "  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ");
const result = source.indexOf("    const area = Buffer.from("), last = source.indexOf('  } else if (mode === "real" || mode === "positive")', result);
assert.ok(result > 0 && last > result);
const outputs = [
  "    assert.match(receipt.engine,/AppleWebKit/);",
  "    assert.equal(receipt.property,47);",
  "    assert.equal(receipt.material,52);",
  '    const edits = [["#52=IFCMATERIAL(\\\'concrete_reinforced_in-situ\\\');","#52=IFCMATERIAL(\\\'Changed concrete\\\');"],["IFCLABEL(\\\'REI30\\\')","IFCLABEL(\\\'Pending fire rating\\\')"]];',
  '    let expectedSource = original.toString("utf8");',
  '    for (const [before,after] of edits) { assert.equal(expectedSource.split(before).length,2); expectedSource=expectedSource.replace(before,after); }',
  '    assert.deepEqual(Buffer.from(receipt.ifc),Buffer.from(expectedSource));',
  "    assert.equal(receipt.nativeDownload,true);",
  "    assert.deepEqual(await readFile(nativeOutput),Buffer.from(expectedSource));",
  '    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);',
  "    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,property:receipt.property,material:receipt.material,fileSha256:sha(expectedSource),nativeDownload:true});",
  '    await writeFile(resolve(output),proof+"\\n",{flag:"wx"});',
  "    console.log(proof);",
].join("\n");
source = source.slice(0, result) + outputs + "\n" + source.slice(last);
plugin({ name: "held-label-webkit", setup(builder) {
  builder.onLoad({ filter: /ifc-system-webkit-runner[.]mjs$/u }, () => ({ contents: source, loader: "js", resolveDir: dirname(runner) }));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
