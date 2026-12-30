import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import ts from "typescript";
import { substituteVariantPlanV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/🟦️.ts";
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts", tree = ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);
const node=tree.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text==="withPreparedComponentCutV1");
if(!node)throw Error("held plan is missing");
const js=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return withPreparedComponentCutV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
test("the held plan substitutes every selected variant package and no other",async()=>{
 const plugins=[{pluginId:"a",productionPackage:"guest-a",alternatePackage:"alt-a",manifest:"alt/a.toml"},{pluginId:"b",productionPackage:"guest-b",alternatePackage:"alt-b",manifest:"alt/b.toml"},{pluginId:"c",productionPackage:"guest-c",alternatePackage:"alt-c",manifest:"alt/c.toml"}],request={variant:"fixture"},base={passes:[{manifest:"/live/Cargo.toml",target:"wasm",profile:"release",packages:["a","b","c"].map(id=>({name:"guest-"+id,manifest:"/live/guest/"+id}))}]};
 const scopes=new Map(), seen:string[][]=[],key=(manifest:string,packages:string[])=>JSON.stringify([manifest,[...packages].sort()]);
 const args=[()=>{},()=>({repositoryRoot:"/live",original:{buildMode:"release"}}),()=>({sourceRoot:"/cut"}),()=>request,()=>[{variant:"fixture",pluginId:"a"}],()=>plugins,()=>base,substituteVariantPlanV1,()=>undefined,()=>undefined,()=>false,()=>[],join,relative,sep,key,(scope:{declarations:string[]})=>seen.push(scope.declarations),scopes];
 const fn=new Function("requireIssuedResourceControlInvocationV1","readNativeCallerAuthorityV1","requireOwnedPlaygroundSourceCutV1","requireOwnedPlaygroundSourceCutRequestV1","playgroundCatalog","variantPluginsForPlaygroundV1","componentSnapshotPlanV1","substituteVariantPlanV1","preparedWgpuRequestSelectionV1","descriptorEmitterPreparedRequestSelectionV1","preparedRendererRequestV1","preparedRendererCargoSelectionsV1","join","relative","sep","key","check","scopes",js)(...args);
 await fn({}, {}, {}, [], new Set(["a","b"]), async()=>"done");
 const db=new Database(":memory:");try{const expected=db.query("select case when value in (?2,?3) then ?4||value else ?5||value end name from json_each(?1)").all(JSON.stringify(["a","b","c"]),"a","b","alt-","guest-").map((row:any)=>row.name); expect(seen).toHaveLength(2); expect(seen[0]!.map(row=>JSON.parse(row)[1])).toEqual(expected);}finally{db.close();}
});
