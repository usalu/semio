import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,relative} from "node:path";
import {inspectMcpPublisherV1,verifyMcpSnapshotCatalogV1} from "../🟦️.ts";
import {checkoutSnapshotBaseV1,withCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {writeCatalogReceiptV1} from "../../../../../🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("the selected real publisher receipt binds the missing component and generation",async()=>{
 const root=process.cwd(),ticket=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"),generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});const out=mkdtempSync(join(generated,"publisher-")),outputRoot=relative(root,out).split("\\").join("/"),ownerRoot=relative(root,generated).split("\\").join("/");
 const corpus=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/📖️generated-projection.json"),"utf8")),row=corpus.entries.find((r:{pluginId:string})=>r.pluginId==="stdio");expect(row).toBeDefined();
 const publication={version:1,ownerRoot,outputRoot,contributions:[{ownerRoot:"✏️s/🔌️plugins/🗄️stdio",packageRoots:["✏️s/🔌️plugins/🗄️stdio"]}]},native={version:1,plugins:[{pluginId:row.pluginId,cratePath:row.cratePath,wasmOut:row.wasmOut,role:row.role,extends:null,capabilities:row.capabilities,activationEvents:row.activationEvents,host:null}],playgrounds:[]};
 const put=(name:string,value:unknown)=>writeFileSync(join(out,name),JSON.stringify(value)+"\n");
 try{put("📣️publication.json",publication);put("🦀️catalog.json",native);put("🔌️plugins.json",[row]);writeCatalogReceiptV1(root,out,[]);const signal=new AbortController().signal,identity={pluginId:row.pluginId,cratePath:row.cratePath};const pinned=await inspectMcpPublisherV1(root,out,identity,signal);expect(pinned.digest).toHaveLength(64);expect(pinned).toMatchObject({...identity,packageName:row.packageName,packageId:row.packageId,role:row.role});
 for(const rowCase of fixture.cases){let allowed=true;try{if(rowCase.name==="wrong-id")await inspectMcpPublisherV1(root,out,{...identity,pluginId:"foreign"},signal,pinned);else if(rowCase.name==="wrong-crate")await inspectMcpPublisherV1(root,out,{...identity,cratePath:"foreign"},signal,pinned);else if(rowCase.name==="changed-generation"){put("🔌️plugins.json",[{...row,capabilities:["changed"]}]);writeCatalogReceiptV1(root,out,[]);try{await inspectMcpPublisherV1(root,out,identity,signal,pinned)}finally{put("🔌️plugins.json",[row]);writeCatalogReceiptV1(root,out,[])}}else if(rowCase.name==="wrong-package"){put("🔌️plugins.json",[{...row,packageName:"wrong-package"}]);writeCatalogReceiptV1(root,out,[]);try{await inspectMcpPublisherV1(root,out,identity,signal)}finally{put("🔌️plugins.json",[row]);writeCatalogReceiptV1(root,out,[])}}else if(rowCase.name==="stale-receipt"){put("🔌️plugins.json",[{...row,capabilities:["changed"]}]);try{await inspectMcpPublisherV1(root,out,identity,signal)}finally{put("🔌️plugins.json",[row])}}else if(rowCase.name==="duplicate-id"){put("🔌️plugins.json",[row,row]);writeCatalogReceiptV1(root,out,[]);try{await inspectMcpPublisherV1(root,out,identity,signal)}finally{put("🔌️plugins.json",[row]);writeCatalogReceiptV1(root,out,[])}}else if(rowCase.name==="duplicate-crate"){put("🦀️catalog.json",{...native,plugins:[native.plugins[0],{...native.plugins[0],pluginId:"other"}]});put("🔌️plugins.json",[row,{...row,pluginId:"other"}]);writeCatalogReceiptV1(root,out,[]);try{await inspectMcpPublisherV1(root,out,identity,signal)}finally{put("🦀️catalog.json",native);put("🔌️plugins.json",[row]);writeCatalogReceiptV1(root,out,[])}}else if(rowCase.name==="wrong-publisher"){put("📣️publication.json",{...publication,contributions:[]});writeCatalogReceiptV1(root,out,[]);try{await inspectMcpPublisherV1(root,out,identity,signal)}finally{put("📣️publication.json",publication);writeCatalogReceiptV1(root,out,[])}}else await inspectMcpPublisherV1(root,out,identity,signal,pinned)}catch{allowed=false}expect(allowed).toBe(rowCase.allowed);using db=new Database(":memory:");expect(db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?7 = ?8 and ?9 = 1 and ?10 = 1 and ?11 = 1 as allowed").get(rowCase.name==="wrong-id"?"foreign":identity.pluginId,identity.pluginId,rowCase.name==="wrong-crate"?"foreign":identity.cratePath,identity.cratePath,rowCase.name==="changed-generation"?"new":"same","same",rowCase.name==="wrong-package"?"wrong-package":row.packageName,row.packageName,+(rowCase.name!=="stale-receipt"),+(!["duplicate-id","duplicate-crate"].includes(rowCase.name)),+(rowCase.name!=="wrong-publisher"))).toEqual({allowed:+rowCase.allowed})}
 }finally{rmSync(out,{recursive:true,force:true})}
},30000);

test("the configured catalog receipt must match the held checkout generation",async()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");
 mkdirSync(generated,{recursive:true});
 const workspace=mkdtempSync(join(generated,"catalog-cut-")),outputRoot="composer/catalog",catalog=join(workspace,outputRoot),base=checkoutSnapshotBaseV1(workspace);
 async function check(expected:boolean){
  await withCheckoutSnapshotV1({workspace,entries:["composer"],settle:false,fresh:true,observation:{settleMilliseconds:0}},async cut=>{
   const operation=verifyMcpSnapshotCatalogV1(workspace,cut.root,join(cut.root,outputRoot),new AbortController().signal);
   if(expected){const verified=await operation;expect(verified).toEqual({sourceDigest:cut.digest,catalogRoot:join(cut.root,outputRoot)});expect(Object.isFrozen(verified)).toBe(true);}
   else await expect(operation).rejects.toThrow("Current selected catalog receipt required");
   await expect(verifyMcpSnapshotCatalogV1(workspace,cut.root,catalog,new AbortController().signal)).rejects.toThrow("publisher output changed");
  });
 }
 try{
  mkdirSync(catalog,{recursive:true});
  for(const [name,value] of [
   ["📣️publication.json",{version:1,ownerRoot:"composer",outputRoot,contributions:[]}],
   ["🦀️catalog.json",{version:1,plugins:[],playgrounds:[]}],
   ["🔌️plugins.json",[]],
  ] as const)writeFileSync(join(catalog,name),JSON.stringify(value));
  writeCatalogReceiptV1(workspace,catalog,[]);
  await check(true);
  writeFileSync(join(catalog,"🔌️plugins.json"),"[]\n");
  await check(false);
 }finally{
  rmSync(base,{recursive:true,force:true});
  rmSync(workspace,{recursive:true,force:true});
 }
},30000);
