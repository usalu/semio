/** ⚖️ Independently inspect the actual browser download with WebIFC 0.0.81. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { massFixture } from "./ifc4-mass-fixture.ts";
const pkg = resolve(import.meta.dirname, "🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg, "package.json")).json()).version, "0.0.81");
const web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js")), api = new web.IfcAPI();
const original = await massFixture("kilogram"), bytes = new Uint8Array(await Bun.file(resolve(import.meta.dirname, "🗑️generated/ifc4-mass-browser.ifc")).arrayBuffer());
assert.equal(new TextDecoder().decode(bytes), original.replace("IFCMASSMEASURE(3.)", "IFCMASSMEASURE(45.E-1)"));
await api.Init(); const model = api.OpenModel(bytes);
try {
  const product = api.GetLine(model, 512), relation = api.GetLine(model, 1201), set = api.GetLine(model, 1200), property = api.GetLine(model, 1197), project = api.GetLine(model, 192), assignment = api.GetLine(model, project.UnitsInContext.value), unit = api.GetLine(model, 999994);
  assert.equal(product.expressID, 512); assert.ok(relation.RelatedObjects.some((v: any) => v.value === 512)); assert.equal(relation.RelatingPropertyDefinition.value, 1200); assert.ok(set.HasProperties.some((v: any) => v.value === 1197));
  assert.equal(property.NominalValue.name, "IFCMASSMEASURE"); assert.equal(property.NominalValue.value, 4.5); assert.equal(property.Unit, null);
  assert.ok(assignment.Units.some((v: any) => v.value === 999994)); assert.equal(unit.UnitType.value, "MASSUNIT"); assert.equal(unit.Prefix.value, "KILO"); assert.equal(unit.Name.value, "GRAM");
  console.log(JSON.stringify({ version: "0.0.81", synthetic: true, product: 512, property: 1197, value: 4.5, unit: "kg", sha256: createHash("sha256").update(bytes).digest("hex") }));
} finally { api.CloseModel(model); api.Dispose(); }
