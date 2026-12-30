import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
const owner=resolve(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts");
test("support roster uses exact ordinary release owners and paths",async()=>{
 const {localSiteBrowserSupportRequestsV1}=await import(owner),{builtPluginModulesRootIn}=await import(resolve(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts"));
 const rows=localSiteBrowserSupportRequestsV1(process.cwd()),db=new Database(":memory:");
 try{const counts=db.query("select count(*) n,count(distinct json_extract(value,?)) paths,count(distinct json_extract(value,?)) owners from json_each(?)").get("$.path","$.owner",JSON.stringify(rows)) as {n:number;paths:number;owners:number};expect(counts).toEqual({n:2,paths:2,owners:2});expect(rows.map((x:{owner:string})=>x.owner)).toEqual(["browser-support:preview2","browser-support:shard"]);expect(rows.every((x:{path:string})=>x.path.startsWith(builtPluginModulesRootIn(process.cwd(),"release")+"/"))).toBe(true)}finally{db.close()}
});

test("real group selects frozen or live custody and checks host contract",async()=>{
 const {readFile}=await import("node:fs/promises"),{join}=await import("node:path"),ts=(await import("typescript")).default;
 const source=await readFile(owner,"utf8"),tree=ts.createSourceFile(owner,source,ts.ScriptTarget.Latest,true),node=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withLocalSiteBrowserGroupV1");
 if(!node)throw Error("group owner missing");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.None}}).outputText;
 const db=new Database(":memory:");
 try{for(const scenario of [{pinned:false,mismatch:false},{pinned:true,mismatch:false},{pinned:true,mismatch:true}]){
  const events:string[]=[],model={root:"/model",descriptor:"/model/descriptor",descriptorPack:"/model/pack",control:{signal:new AbortController().signal},receipt:{sourceTreeDigest:"source",provenanceSha256:"prov",packageId:"pkgid",wasmSha256:"sha"}},group={artifacts:[
   {path:"/modules/item",files:["pkg.js"],fileDigests:{},fileBytes:{}},{path:"/modules/.r/item",files:["receipt.json"]},
   {owner:"browser-support:preview2",files:["x"]},{owner:"browser-support:shard",files:["x"]}
  ],control:model.control,recheck:async()=>{events.push("group")}};
  const deps:Record<string,unknown>={requirePinnedLocalSiteSelectionV1:()=>{},registryModuleDirectories:()=>[],builtPluginModulesRootIn:()=>"/modules",artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:100,maximumFiles:10}}}},moduleDirectoryName:()=>"item",join,componentModuleOwnerV1:()=>"browser",maximumEvidenceBytes:100,localSiteBrowserSupportRequestsV1:()=>[],withRepositoryCacheStoreV1:async(_w:unknown,_s:unknown,_i:unknown,phase:unknown,fn:Function)=>fn({storage:{},control:phase},phase),withRepositoryArtifactGroupV1:async(_o:unknown,fn:Function)=>fn({group:true}),withRepositoryArtifactGroupTaskV1:async(_g:unknown,_i:unknown,fn:Function)=>fn(group),readArtifactBytesV1:async()=>Buffer.from("{}"),decode:(v:Uint8Array)=>new TextDecoder().decode(v),verifyInspectedBrowserReceiptV1:()=>true,encodeComponentReceiptV1:()=>"",COMPONENT_SOURCES_FILE:"sources",COMPONENT_RECEIPT_FILE:"receipt",verifyOrdinaryBrowserBindingV1:()=>{},hostGuestContractIdentityV1:async()=>({schema:"v1",digest:"one"}),readHostGuestContractIdentityV1:async()=>({schema:"v1",digest:scenario.mismatch?"two":"one"}),withLocalSiteSourceProofV1:async(_w:unknown,_m:unknown,_d:unknown,_s:unknown,fn:Function)=>{events.push("live");return fn(async()=>events.push("source"))},withFrozenLocalSiteModelsV1:async(_w:unknown,_i:unknown,c:unknown,_l:unknown,_g:unknown,_v:unknown,fn:Function)=>{events.push("frozen");return fn([model],async()=>events.push("source"),c)},withComponentModelV1:async(_w:unknown,_i:unknown,_v:unknown,_c:unknown,fn:Function)=>fn(model)};
  const run=new Function(...Object.keys(deps),code+";return withLocalSiteBrowserGroupV1")( ...Object.values(deps)),support=async(_g:unknown,body:Function)=>{events.push("support");return body()},pinned=scenario.pinned?{lane:{},generations:{},control:model.control}:undefined;
  let ok=true;try{await run("/workspace",{},model.control,[{pluginId:"p",cratePath:"crate",packageName:"pkg",packageId:"pkgid"}],["p"],async()=>{events.push("body")},scenario.pinned?support:undefined,pinned)}catch{ok=false}
  const oracle=db.query("select case when ?1=1 and ?2=1 then 0 else 1 end ok").get(Number(scenario.pinned),Number(scenario.mismatch)) as {ok:number};
  expect(Number(ok)).toBe(oracle.ok);expect(events.includes(scenario.pinned?"frozen":"live")).toBe(true);expect(events.includes("body")).toBe(ok);if(scenario.pinned)expect(events).toContain("support");
 }}finally{db.close()}
});
