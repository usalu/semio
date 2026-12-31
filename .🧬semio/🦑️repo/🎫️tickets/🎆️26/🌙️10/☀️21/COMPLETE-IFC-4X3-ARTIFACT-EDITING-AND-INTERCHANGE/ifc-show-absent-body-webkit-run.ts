/** 🍎 Verifies individual selected-body visibility and native download in system WebKit. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
import spec from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.json";

const root = import.meta.dirname;
const index = Number(process.env.IFC_SELECTED_WEBKIT_CASE ?? "0");
const row = spec.cases[index];
assert.ok(row);
const fixture = resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy", row.fixture);
const path = "./🗑️generated/r363-selected-case-" + index + ".js";
const script = readFileSync(resolve(root, "ifc-show-absent-body-webkit-probe.js"), "utf8");
writeFileSync(resolve(root, path), "globalThis.ifcShowSelectedCase=" + JSON.stringify(row) + ";\n" + script);
const runner = resolve(root, "ifc-system-webkit-runner.mjs");
let source = readFileSync(runner, "utf8");
const once = (from: string, to: string) => {
  assert.equal(source.split(from).length, 2, from);
  source = source.replace(from, () => to);
};
once("./ifc-system-webkit-quantity-probe.js", path);
const startFixture = source.indexOf("const fixture = await readFile(resolve(", source.indexOf('if (mode === "quantity")'));
const endFixture = source.indexOf('  files.set("proof-quantity.ifc"', startFixture);
assert.ok(startFixture > 0 && endFixture > startFixture);
source = source.slice(0, startFixture) + "const fixture = await readFile(" + JSON.stringify(fixture) + ");\n  assert.equal(sha(fixture)," + JSON.stringify(row.source) + ");\n" + source.slice(endFixture);
const start = source.indexOf('  child = spawn('), end = source.indexOf('    application.href', start);
assert.ok(start > 0 && end > start);
source = source.slice(0, start) + "  child = spawn(resolve(host), [\n" + source.slice(end);
once("  let admissionTail = ", "  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ");
const result = source.indexOf("    const area = Buffer.from("), last = source.indexOf('  } else if (mode === "real" || mode === "positive")', result);
assert.ok(result > 0 && last > result);
const outputs = [
  "    assert.match(receipt.engine,/AppleWebKit/);",
  "    assert.equal(receipt.displayed," + row.product + ");",
  "    assert.equal(receipt.hidden," + row.sibling + ");",
  "    assert.deepEqual(Buffer.from(receipt.ifc),original);",
  "    assert.equal(receipt.nativeDownload,true);",
  "    assert.deepEqual(await readFile(nativeOutput),original);",
  '    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);',
  "    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,displayed:receipt.displayed,hidden:receipt.hidden,fileSha256:sha(original),nativeDownload:true});",
  '    await writeFile(resolve(output),proof+"\\n",{flag:"wx"});',
  "    console.log(proof);",
].join("\n");
source = source.slice(0, result) + outputs + "\n" + source.slice(last);
plugin({ name: "individual-visibility-webkit", setup(builder) {
  builder.onLoad({ filter: /ifc-system-webkit-runner[.]mjs$/u }, () => ({ contents: source, loader: "js", resolveDir: dirname(runner) }));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
