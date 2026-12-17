import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const [cataloguePath, recordsPath] = process.argv.slice(2);
const catalogue = await readFile(cataloguePath, "utf8");
const records = await readFile(recordsPath, "utf8");

function region(text, start, end) {
    const from = text.indexOf(start);
    const to = text.indexOf(end, from + start.length);
    assert(from >= 0 && to > from, start);
    return text.slice(from, to);
}
function names(text, pattern) {
    return [...text.matchAll(pattern)].map(([, name]) => name).sort();
}
function verify(text) {
    const recipes = names(region(text, "pub enum MeasureRecipe {", "\n}"), /^ {4}([A-Z]\w*)\s*\{/gm);
    const measures = names(region(records, "pub enum ProcessMeasure {", "\n}"), /^ {4}([A-Z]\w*)\s*\{/gm);
    const kind = region(text, "pub fn measure_kind(&self)", "\n    }\n}");
    const capability = region(text, "let mut measure = match &capability.recipe {", "\n    };");
    const poses = region(text, "let pose = match &mut measure {", "\n        };");
    assert(recipes.length >= 40 && measures.length >= 40, "expected complete records");
    assert(!kind.includes("ProcessMeasure::"), "kind dispatch contains a measure constructor");
    assert.deepEqual(names(kind, /MeasureRecipe::(\w+)/g), recipes, "kind dispatch");
    assert.deepEqual(names(capability, /MeasureRecipe::(\w+)/g), recipes, "capability dispatch");
    assert.deepEqual(names(poses, /ProcessMeasure::(\w+)/g), measures, "pose dispatch");
    return {recipes: recipes.length, measures: measures.length};
}

const counts = verify(catalogue);
const curing = catalogue.split("\n").find(line => line.includes("=> ProcessMeasure::CuringCompoundSpray {"));
assert(curing, "curing measure constructor");
assert.throws(() => verify(catalogue.replace(curing + "\n", "").replace("        match self {\n            MeasureRecipe::DiscCut", "        match self {\n" + curing + "\n            MeasureRecipe::DiscCut")), /kind dispatch contains a measure constructor/);
assert.throws(() => verify(catalogue.replace(" | ProcessMeasure::CuringCompoundSpray { .. }", "")), /pose dispatch/);
console.log(JSON.stringify({...counts, regressionCases: 2}));
