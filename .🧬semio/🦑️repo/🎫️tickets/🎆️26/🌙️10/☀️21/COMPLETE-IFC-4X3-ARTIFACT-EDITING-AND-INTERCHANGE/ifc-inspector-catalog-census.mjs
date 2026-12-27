/** 🔎️ Compares the inspector's active inherited slots with the IFC4.3 ADD2 declarations. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const standards = process.argv[2];
assert.ok(standards);
const ifc4 = resolve(standards, "4️⃣4/🪆️subsets/✳️any/🧬️schema");
const ifc43 = resolve(standards, "🔖️4x3/🪆️subsets/✳️any/🧬️schema");
const { ifc4IsSubtype } = await import(pathToFileURL(resolve(ifc4, "📚️catalog/🟦️.ts")));
const { ifc4x3Catalog, ifcAttributeDeclarations, ifcIsSubtype } = await import(pathToFileURL(resolve(ifc43, "📚️catalog/🟦️.ts")));
const { attributes, families } = JSON.parse(await readFile(resolve(ifc4, "🔎️semantics/🔣️.json"), "utf8"));
const rows = new Set();
const missing = [], wrongName = [], wrongOptionality = [], nativeConflicts = [];
let sharedSlots = 0, nativeFamilySlots = 0;

for (const name of Object.keys(ifc4x3Catalog.entities)) {
  const declarations = ifcAttributeDeclarations(name);
  assert.ok(declarations);
  for (const field of attributes) {
    const shared = families[field.family].some(base => ifc4IsSubtype(name, base));
    const native = families[field.family].some(base => ifcIsSubtype(name, base));
    if (native) nativeFamilySlots++;
    if (native && !shared) missing.push([name, field.id]);
    if (!shared && !native) continue;
    const declaration = declarations[field.index];
    const fieldName = field.id[0].toUpperCase() + field.id.slice(1);
    if (native && (declaration?.name !== fieldName || declaration.optional !== field.optional)) {
      nativeConflicts.push([name, fieldName, declaration?.name, declaration?.optional]);
    }
    if (!shared) continue;
    sharedSlots++;
    rows.add(name);
    if (declaration?.name !== fieldName) wrongName.push([name, fieldName, declaration?.name]);
    if (declaration?.optional !== field.optional) wrongOptionality.push([name, fieldName, declaration?.optional]);
  }
}

console.log(JSON.stringify({
  declaredClasses: Object.keys(ifc4x3Catalog.entities).length,
  sharedClasses: rows.size,
  sharedSlots,
  nativeFamilySlots,
  missingCount: missing.length,
  missingExamples: missing.slice(0, 6),
  wrongNameCount: wrongName.length,
  wrongNameExamples: wrongName.slice(0, 6),
  wrongOptionalityCount: wrongOptionality.length,
  wrongOptionalityExamples: wrongOptionality.slice(0, 6),
  nativeConflictCount: nativeConflicts.length,
  nativeConflictExamples: nativeConflicts.slice(0, 6),
}, null, 2));
