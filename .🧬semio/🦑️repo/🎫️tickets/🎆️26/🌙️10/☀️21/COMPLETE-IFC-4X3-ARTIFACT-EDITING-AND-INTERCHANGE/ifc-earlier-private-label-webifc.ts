import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const pkg = resolve(import.meta.dirname, "🗑️generated/web-ifc-proof");
const web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js"));
const api = new web.IfcAPI(); await api.Init();
try {
 for (const edition of ["IFC4", "IFC2X3"] as const) {
  const source = await makeFixture(edition), model = api.OpenModel(Buffer.from(source));
  try {
   assert.equal(api.GetModelSchema(model), edition);
   const product = edition === "IFC4" ? 30 : 17;
   const property = api.GetLine(model, 9001), set = api.GetLine(model, 9002), relation = api.GetLine(model, 9003);
   assert.equal(property.Name.value, "Reference"); assert.equal(property.NominalValue.value, "Reference A"); assert.equal(property.Unit, null);
   assert.equal(set.HasProperties.length, 1); assert.equal(set.HasProperties[0].value, 9001);
   assert.equal(relation.RelatedObjects.length, 1); assert.equal(relation.RelatedObjects[0].value, product); assert.equal(relation.RelatingPropertyDefinition.value, 9002);
   const raw = api.GetRawLineData(model, 9001); assert.equal(raw.arguments[2].typecode, web.IFCLABEL);
   console.log(JSON.stringify({ edition, generatedSha256: createHash("sha256").update(source).digest("hex"), product, typed: "IFCLABEL", value: property.NominalValue.value, status: "pass" }));
  } finally { api.CloseModel(model); }
  const beforeLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);";
  const afterLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('T\\X2\\00E4\\X0\\g 42'),$);";
  assert.equal(source.split(beforeLine).length, 2);
  const edited = source.replace(beforeLine, afterLine), oldModel = api.OpenModel(Buffer.from(source)), newModel = api.OpenModel(Buffer.from(edited));
  try {
   assert.equal(edited.replace(afterLine, beforeLine), source);
   assert.equal(api.GetLine(newModel, 9001).NominalValue.value, "Täg 42");
   assert.equal(api.GetRawLineData(newModel, 9001).arguments[2].typecode, web.IFCLABEL);
   const ids = api.GetAllLines(oldModel), next = api.GetAllLines(newModel); assert.equal(ids.size(), next.size());
   for (let i = 0; i < ids.size(); i++) { const id = ids.get(i), old = api.GetRawLineData(oldModel, id), current = api.GetRawLineData(newModel, id); if (id === 9001) { const amended = structuredClone(old); amended.arguments[2] = current.arguments[2]; assert.deepEqual(current, amended); } else assert.deepEqual(current, old); }
   console.log(JSON.stringify({ edition, syntheticEdit: true, editedSha256: createHash("sha256").update(edited).digest("hex"), unchangedRecords: ids.size() - 1, status: "pass" }));
  } finally { api.CloseModel(oldModel); api.CloseModel(newModel); }
  for (const variant of ["property-shared", "set-shared", "relation-shared", "type-owned", "property-dependency", "wrong-type"]) {
   const altered = await makeFixture(edition, variant), handle = api.OpenModel(Buffer.from(altered));
   try {
    let setRefs = 0, propertyRefs = 0;
    const visit = (value: any) => { if (Array.isArray(value)) { for (const item of value) visit(item); return; } if (!value || typeof value !== "object") return; if (value.type === web.REF) { if (value.value === 9002) setRefs++; if (value.value === 9001) propertyRefs++; } for (const item of Object.values(value)) if (typeof item === "object") visit(item); };
    const ids = api.GetAllLines(handle); for (let i = 0; i < ids.size(); i++) visit(api.GetRawLineData(handle, ids.get(i)).arguments);
    const relation = api.GetLine(handle, 9003), raw = api.GetRawLineData(handle, 9001);
    assert.ok(setRefs !== 1 || propertyRefs !== 1 || relation.RelatedObjects.length !== 1 || raw.arguments[2].typecode !== web.IFCLABEL, `${edition} ${variant}`);
    console.log(JSON.stringify({ edition, variant, setRefs, propertyRefs, related: relation.RelatedObjects.length, label: raw.arguments[2].typecode === web.IFCLABEL, status: "refuse" }));
   } finally { api.CloseModel(handle); }
  }
 }
} finally { api.Dispose(); }
