/** 📦 Allows privately owned nondimensional occurrence fields alongside the wall quantity set. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as large} from "./ifc-standalone-r354-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const wall=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/wall-quantity-depth.ts");
function once(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
export const updates=new Map(large);
let source=updates.get(wall)??readFileSync(wall,"utf8");
const related=" const qrels=owners.filter(e=>e.name===\"IFCRELDEFINESBYPROPERTIES\");if(qrels.length!==1||one(qrels[0].args[4])!==product)fail();";
const admitted=" const qrels:typeof owners=[];\n for(const relation of owners){\n  if(relation.name!==\"IFCRELDEFINESBYPROPERTIES\")continue;\n  if(relation.args.length!==6||one(relation.args[4])!==product)fail();\n  const id=v.reference(relation.args[5]),definition=id===undefined?undefined:entities.get(id);\n  if(definition?.name===\"IFCELEMENTQUANTITY\"){qrels.push(relation);continue;}\n  const properties=get(id,\"IFCPROPERTYSET\",5),items=v.aggregate(properties.args[4]);\n  if(v.text(properties.args[2])!==\"Pset_WallCommon\"||!items?.length)fail();\n  only(properties.id,relation.id);protectedIds.add(relation.id);\n  for(const item of items){\n   const property=get(v.reference(item),\"IFCPROPERTYSINGLEVALUE\",4),value=v.typed(property.args[2]);\n   const name=v.text(property.args[0]);\n   const independent=name===\"Reference\"&&(value?.name===\"IFCLABEL\"||value?.name===\"IFCIDENTIFIER\")||\n     (name===\"LoadBearing\"||name===\"IsExternal\")&&value?.name===\"IFCBOOLEAN\";\n   if(!independent||!v.unset(property.args[3]))fail();\n   only(property.id,properties.id);\n   protectedIds.delete(property.id);\n   await step();\n  }\n  await step();\n }\n if(qrels.length!==1)fail();";
source=once(source,related,admitted);
updates.set(wall,source);
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-wall-independent-properties",updates,plan,planFile:"ifc-standalone-r355-plan.json",
});
