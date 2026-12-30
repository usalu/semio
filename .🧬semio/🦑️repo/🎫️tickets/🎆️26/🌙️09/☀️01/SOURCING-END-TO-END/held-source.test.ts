import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./held-source-cases.json" with {type:"json"};
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts";
test("held site pins its caller, lease, receipt and checkout across publication", async () => {
 const source=readFileSync(file,"utf8"), tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true);
 const nodes=tree.statements.filter(node=>ts.isFunctionDeclaration(node)&&["requirePinnedLocalSiteSelectionV1","withFrozenLocalSiteHeldModelsV1","withLocalSiteHeldModelsAtSourceV1"].includes(node.name?.text??""));
 expect(nodes.length).toBe(3);
 const code=ts.transpileModule(nodes.map(node=>node.getText(tree).replace(/^export /u,"")).join("\n")+";return {requirePinnedLocalSiteSelectionV1,withFrozenLocalSiteHeldModelsV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const row of cases){
  const invocation={capabilities:{}},control={signal:new AbortController().signal},lane={},model={intent:{pluginId:"sourcing",cratePath:"crate",mode:"release"},control,sources:{rows:[["x","a"]],sourceTreeDigest:"d"},receipt:{sourceTreeDigest:row.mutation==="digest"?"bad":"d"},recheck:async()=>{}};let alive=true,checks=0;
  const ports={readNativeCallerAuthorityV1:()=>({repositoryRoot:"/repo",originalRoot:"/repo",sourceRoot:"/repo",codeRoot:"/repo",original:{arguments:["repo","dev","browser-site","sourcing","release"],buildMode:"release"}}),nativeBrowserSiteSelectionV1:()=>({variant:"sourcing",componentSource:row.mutation==="foreign-selection"?"b".repeat(64):"a".repeat(64)}),requireIssuedResourceControlInvocationV1:()=>{},requireIssuedResourceControlDescendantV1:()=>{if(row.mutation==="control")throw Error("control")},checkResourceLeaseControl:()=>{},requireFrozenReleaseSourceLaneV1:(_i:unknown,value:unknown)=>{if(value!==lane||!alive)throw Error("lane");return {sourceRoot:"/cut",sourceDigest:"a".repeat(64)}},componentSourcesV1:()=>({rows:model.sources.rows,sourceTreeDigest:"d"}),assertComponentCheckoutProvenancesV1:async()=>{checks++;if(row.mutation==="source")throw Error("source")}};
  const api=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true;
  try {const pin=row.mutation==="missing"?undefined:{control,lane:row.mutation==="foreign"?{}:lane};api.requirePinnedLocalSiteSelectionV1(invocation,pin);await api.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[model],async(recheck:()=>Promise<void>)=>{await recheck();if(row.mutation==="retired")alive=false;});} catch {accepted=false;}
  expect(accepted,row.name).toBe(row.accepted);if(row.accepted)expect(checks).toBe(3);
 }
});
