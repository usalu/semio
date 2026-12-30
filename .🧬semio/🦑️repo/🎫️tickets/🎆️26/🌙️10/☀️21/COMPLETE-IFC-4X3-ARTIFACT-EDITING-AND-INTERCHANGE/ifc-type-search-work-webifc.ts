/** 🏷️ Checks large Unicode entity search candidates independently with WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import vector from "./ifc-type-search-work-cases.json";

const dir=resolve(import.meta.dirname,"🗑️generated"), pkg=resolve(dir,"web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const bytes=new Uint8Array(await Bun.file(resolve(dir,"ifc-type-search-original.ifc")).arrayBuffer());
const model=api.OpenModel(bytes);
try{
  const groups=api.GetLineIDsWithType(model,web.IFCGROUP);
  assert.equal(groups.size(),vector.total);
  const names=Array.from({length:groups.size()},(_,i)=>api.GetLine(model,groups.get(i)).Name.value as string);
  assert.equal(names.filter(name=>name.startsWith("Bim Änderung ")).length,vector.named);
  assert.equal(api.GetLineType(model,16),web.IFCWALL);
  console.log(JSON.stringify({groups:groups.size(),matching:vector.named,wall:16,sha256:createHash("sha256").update(bytes).digest("hex")}));
}finally{api.CloseModel(model);api.Dispose();}
