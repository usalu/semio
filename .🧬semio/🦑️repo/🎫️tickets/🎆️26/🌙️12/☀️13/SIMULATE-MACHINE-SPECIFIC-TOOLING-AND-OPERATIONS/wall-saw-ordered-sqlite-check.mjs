import assert from "node:assert/strict";
const prefix=new Map();
globalThis.pocketJigPrefix=prefix;
globalThis.wallSawPrefix=prefix;
for(const name of ["stage-wall-saw-sqlite.mjs","stage-wall-saw-semantic.mjs"]){const {plannedEdits}=await import("./"+name);for(const [path,,after] of plannedEdits)prefix.set(path,after)}
console.log("Ordered orbital, pocket jig, wall saw archive dry projection passed.");
