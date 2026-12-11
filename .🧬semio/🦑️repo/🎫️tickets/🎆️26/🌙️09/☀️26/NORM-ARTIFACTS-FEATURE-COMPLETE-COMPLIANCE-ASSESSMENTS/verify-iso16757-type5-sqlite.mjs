import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, writeFileSync, rmSync, mkdirSync } from "node:fs";
import { registerHooks } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL, fileURLToPath } from "node:url";
import { DatabaseSync } from "node:sqlite";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any");
const ticket = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS");
const framework = resolve("🧰️framework/📦️packages/🟦️typescript");
const exports = JSON.parse(readFileSync(join(framework, "package.json"), "utf8")).exports;
registerHooks({
  resolve(specifier, context, next) {
    if (specifier === "bun:sqlite") return {url:"data:text/javascript,export { DatabaseSync as Database } from 'node:sqlite'",shortCircuit:true};
    if (specifier === "@semio-tech/norm-js/registry/contract") return {url:pathToFileURL(resolve("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts")).href,shortCircuit:true};
    if (specifier.startsWith("@semio-tech/framework/")) {
      const target = exports["." + specifier.slice("@semio-tech/framework".length)];
      if (typeof target === "string") return {url:pathToFileURL(join(framework,target)).href,shortCircuit:true};
    }
    return next(specifier,context);
  },
  load(url,context,next) {
    if (context.importAttributes?.type === "text") return {format:"module",source:"export default "+JSON.stringify(readFileSync(fileURLToPath(url),"utf8")),shortCircuit:true};
    return next(url,context);
  },
});
const archive = "🚪️io/🪶️sqlite/📸️snapshot";
const read = path => JSON.parse(readFileSync(join(root,path),"utf8"));
const fixture = read(archive+"/🧪️tests/🧫️fixtures/🔣️.json");
const cases = read(archive+"/🧪️tests/🧫️fixtures/type5.json");
const manufacturerEdit = read("🧪️tests/🧫️fixtures/🧬️mutations/🏭️change-manufacturer-id/✅apply/🔣️.after.json");
const manufacturerId = manufacturerEdit.catalogue.manufacturer.id;
const manufacturerName = read("🧬️schema/🧪️tests/⚖️compliance/🔣️ifc-library.json").manufacturerName;
const native = fixture.snapshot;
native.catalogue.manufacturer.id = manufacturerId;
native.catalogue.manufacturer.names.preferred.text = manufacturerName;
native.catalogue.products[0].type5 = cases.product;
native.catalogue.products[0].variants[0].type5 = cases.variant;
const {parseIso16757Snapshot,parseType5Evidence,parseCatalogueValue,parseGeometryNode,parsePartNumberRule} = await import(pathToFileURL(join(root,"🧬️schema/📸️snapshot/🟦️.ts")).href);
assert.deepEqual(parseIso16757Snapshot(native).catalogue.products[0].type5,cases.product);
assert.deepEqual(parseCatalogueValue({kind:"controlled",value:"x",listId:"list"}),{kind:"controlled",value:"x",listId:"list"});
assert.deepEqual(parseCatalogueValue({kind:"reference",targetId:"target"}),{kind:"reference",targetId:"target"});
assert.throws(()=>parseCatalogueValue({kind:"controlled",value:"x",list_id:"list"}));
assert.throws(()=>parseCatalogueValue({kind:"reference",target_id:"target"}));
const reference={node:"reference",geometryId:"geometry"};
const transform={node:"transform",translation:[0,0,0],rotationDeg:[0,0,0],child:reference};
assert.deepEqual(parseGeometryNode(transform),transform);
assert.throws(()=>parseGeometryNode({node:"reference",geometry_id:"geometry"}));
assert.deepEqual(parsePartNumberRule({kind:"table",rows:[],outputColumn:"part"}),{kind:"table",rows:[],outputColumn:"part"});
assert.deepEqual(parsePartNumberRule({kind:"script",functionId:"part",source:"x"}),{kind:"script",functionId:"part",source:"x"});
assert.throws(()=>parsePartNumberRule({kind:"script",function_id:"part",source:"x"}));
assert.deepEqual(parseType5Evidence(cases.product),cases.product);
assert.deepEqual(parseType5Evidence(cases.variant),cases.variant);
assert.deepEqual(parseType5Evidence(cases.pending),cases.pending);

function owned(v){if(v===0.5)return{bits:0x3fe0000000000000n};if(Array.isArray(v))return v.map(owned);if(v!==null&&typeof v==="object")return Object.fromEntries(Object.entries(v).map(([k,a])=>[k,owned(a)]));return v}
function value(v){v.kind=v.kind[0].toUpperCase()+v.kind.slice(1);if(v.kind==="Integer")v.value=BigInt(v.value);if(v.kind==="List")v.items=v.items.map(value);return v}
function node(v){if(v===null)return null;v.node=v.node[0].toUpperCase()+v.node.slice(1);if(v.node==="Primitive")v.parameters=new Map(Object.entries(v.parameters));if(v.node==="Transform")v.child=node(v.child);if(v.node==="Boolean")v.children=v.children.map(node);return v}
const s=owned(native);
for(const a of s.catalogue.productSeries)a.sharedPropertyValues=new Map(Object.entries(a.sharedPropertyValues).map(([k,v])=>[k,value(v)]));
for(const a of s.catalogue.products){for(const d of a.parameterDomains){d.allowedValues=d.allowedValues.map(value);if(d.defaultValue!==null)d.defaultValue=value(d.defaultValue)}for(const v of a.variants){v.parameterValues=new Map(Object.entries(v.parameterValues).map(([k,v])=>[k,value(v)]));for(const p of v.propertyValues)p.value=value(p.value)}for(const p of a.staticProperties)p.value=value(p.value)}
s.catalogue.accessories=new Map(Object.entries(s.catalogue.accessories));s.catalogue.compositions=new Map(Object.entries(s.catalogue.compositions));s.catalogue.extensions.fields=new Map(Object.entries(s.catalogue.extensions.fields).map(([k,v])=>[k,{kind:"Text",value:v}]));
s.geometry.objects=new Map(Object.entries(s.geometry.objects).map(([k,v])=>{v.shape=node(v.shape);v.symbolic=node(v.symbolic);v.parameterBindings=new Map(Object.entries(v.parameterBindings));return[k,v]}));
for(const v of s.selection.constraints)v.value=value(v.value);s.partNumberInputs=new Map(Object.entries(s.partNumberInputs).map(([k,v])=>[k,value(v)]));s.partNumberRule.kind=s.partNumberRule.kind[0].toUpperCase()+s.partNumberRule.kind.slice(1);if(s.partNumberRule.kind==="Table")s.partNumberRule.rows=s.partNumberRule.rows.map(r=>new Map(Object.entries(r)));s.scriptLimits.timeoutMs=BigInt(s.scriptLimits.timeoutMs);
const {iso16757SnapshotToSqliteDatabase:project,iso16757SnapshotFromSqliteDatabase:restore}=await import(pathToFileURL(join(root,archive,"🟦️.ts")).href);
const {exportSqliteDatabase,importSqliteDatabase}=await import("@semio-tech/framework/io/sqlite-snapshot");
const projected=await project(s);assert.deepEqual(await restore(projected),s);
const generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});const work=mkdtempSync(join(generated,"iso16757-"));
try{
  const file=join(work,"snapshot.sqlite");writeFileSync(file,await exportSqliteDatabase(projected));
  const db=new DatabaseSync(file);
  try{
    assert.equal(db.prepare("PRAGMA integrity_check").get().integrity_check,"ok");assert.equal(db.prepare("PRAGMA foreign_key_check").all().length,0);
    const manufacturer = db.prepare("SELECT d.manufacturer_id, n.preferred_text FROM iso16757_document d JOIN iso16757_names n ON d.manufacturer_names_id = n.id").get();
    assert.deepEqual({...manufacturer}, {manufacturer_id: manufacturerId, preferred_text: manufacturerName});
    const row=db.prepare("SELECT geometry_id, result, assessed_class_id, assessed_geometry_fingerprint, assessor, assessed_at FROM iso16757_product_type5").get();
    assert.deepEqual({...row},{geometry_id:"product-geometry",result:"recognized",assessed_class_id:"class",assessed_geometry_fingerprint:"sha256:abc",assessor:"reviewer",assessed_at:"2026-12-10"});
    db.exec("UPDATE iso16757_product_type5 SET assessor='Independent editor', assessed_geometry_fingerprint='sha256:edited', assessed_at='2026-12-12'; UPDATE iso16757_variant_type5 SET result=NULL, assessed_class_id=NULL, assessed_geometry_fingerprint=NULL, assessor=NULL, assessed_at=NULL");
  }finally{db.close()}
  const back=await restore(await importSqliteDatabase(readFileSync(file)));
  assert.deepEqual(back.catalogue.products[0].type5,{geometryId:"product-geometry",recognition:{...cases.product.recognition,assessor:"Independent editor",assessedGeometryFingerprint:"sha256:edited",assessedAt:"2026-12-12"}});
  assert.deepEqual(back.catalogue.products[0].variants[0].type5,cases.pending);
  const expected=structuredClone(s);expected.catalogue.products[0].type5=back.catalogue.products[0].type5;expected.catalogue.products[0].variants[0].type5=cases.pending;assert.deepEqual(back,expected);
  expected.catalogue.products[0].type5=null;expected.catalogue.products[0].variants[0].type5=null;assert.deepEqual(await restore(await importSqliteDatabase(await exportSqliteDatabase(await project(expected)))),expected);
}finally{rmSync(work,{recursive:true,force:true})}
console.log("ISO 16757 TypeScript and SQLite preserved manufacturer evidence and Type 5 provenance, pending and absent cases.");
