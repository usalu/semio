import assert from "node:assert/strict";
const files = new Map(globalThis.curingCompoundPrefix ?? []);
const originals = new Map();
globalThis.curingCompoundPrefix = files;
for (const stage of ["wire", "flow-unit", "records", "catalogue", "flow", "replay", "placement"]) {
    const {plannedEdits} = await import("./stage-curing-compound-" + stage + ".mjs");
    for (const [path,before,after] of plannedEdits) {
        if (!originals.has(path)) originals.set(path,before);
        assert.deepEqual(files.get(path) ?? before, before,path);
        files.set(path,after);
    }
}
export const plannedEdits = Array.from(originals,([path,before]) => [path,before,files.get(path)]);
console.log("Curing Compound staged schema, units, Flow and catalogue across " + plannedEdits.length + " paths.");
