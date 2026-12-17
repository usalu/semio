import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const path = root + "🚪️io/🪶️sqlite/📸️snapshot/🧮️semantic/🦀️.rs";
const before = globalThis.pocketJigPrefix?.get(path) ?? await Bun.file(path).text();
const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const settings = Object.keys(fixture.cases[0].tool).map(field => field.replace(/[A-Z]/g, c => "_" + c.toLowerCase()));
const scalars = [...settings.map(name => "*" + name), "entry[0]", "entry[1]", "entry[2]"];
const recipe = "MeasureRecipe::PocketJigDrill{" + settings.join(",") + "}=>s.texts(["
    + settings.map(name => name + ".as_str()").join(",") + "])?,";
const measure = "ProcessMeasure::PocketJigDrill{" + settings.join(",") + ",entry}=>{s.add("
    + scalars.length * 8 + ")?;for value in [" + scalars.join(",") + "]{s.float(value)?;}},";
let after = before;
for (const [anchor, arm] of [["MeasureRecipe::ThicknesserPass{", recipe], ["ProcessMeasure::ThicknesserPass{", measure]]) {
    assert.equal(after.split(anchor).length, 2);
    after = after.replace(anchor, arm + "\n  " + anchor);
}
const format = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe"});
assert.equal(format.exitCode, 0, format.stderr.toString());
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [[path, before, after]];
console.log("Staged native pocket-jig semantic accounting for " + scalars.length + " words and " + settings.length + " bindings.");
