import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import ts from "typescript";
import vector from "./wgpu-same-id-vectors.json" with {type:"json"};

const base="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation";
const {requireBootVerdictsV1,requiredBootDecisionV1,retryRequiredActivationV1}=await import(resolve(base,"🔁️host-stale/🟦️.ts"));
const {playgroundActivationRequiredV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧮️passes/🟦️.ts"));
const {verifyCommittedExtensionV1,createExtensionPublicationGateV1,createExtensionRouteGuardV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚀️activation-vite-plugin/🛡️extension-route/🟦️.ts"));
const {wgpuBrowserMounts}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🟦️.ts"));
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const old=hash(vector.support+vector.componentA),replacement=hash(vector.support+vector.componentB);

test("same ID current source cannot serve bytes under an older activation",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","plugin","variant","componentA","componentB","support"],properties:{version:{const:1},plugin:{type:"string"},variant:{type:"string"},componentA:{type:"string",pattern:"^[a-f0-9]{64}$"},componentB:{type:"string",pattern:"^[a-f0-9]{64}$"},support:{type:"string",pattern:"^[a-f0-9]{64}$"}},additionalProperties:false},vector)).toBe(true);
 const db=new Database(":memory:");try{expect(db.query<{same:number},[string,string]>("select ?1 = ?2 as same").get(old,replacement)!.same).toBe(0);}finally{db.close();}
 const owner=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"),source=readFileSync(owner,"utf8"),file=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="serveWgpuPlayground");expect(node).toBeDefined();
 const text=node!.getText(file).replace(/await import\([^)]*\)/g,"await Promise.resolve(ports)"),code=ts.transpileModule(text+";return serveWgpuPlayground;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const events:string[]=[],receipt={variant:vector.variant,profile:"prototype",plugins:[{pluginId:vector.plugin,artifactSha256:old}]},ids=new Set([vector.plugin]);
 const ports={stagedComponentFacts:(_root:string,id:string)=>({pluginId:id,kind:"prepared"}),ServeScript:class{async run(){events.push("serve");}},ActivationScript:class{async runWithRequired(){events.push("activate");}},PreparationScript:class{async run(){events.push("prepare");}}};
 const bindings={ports,join,playgroundCatalog:()=>[{variant:vector.variant,ports:{wgpu:1234}}],developmentRuntimeRoot:()=>"/runtime",publicationMissing:()=>false,ACTIVATION_RECEIPT_FILE:"receipt",builtPluginModulesRootIn:()=>"/modules",preparedComponentVerdict:(value:unknown)=>value,moduleDirectoryName:(id:string)=>id,runtimeCatalogBuildInventoryV1:()=>({moduleDirectories:{}}),requireBootVerdictsV1,requiredBootDecisionV1,playgroundActivationRequiredV1,readActivationReceipt:()=>receipt,playgroundComponentPassesV1:()=>[],preparePlaygroundModels:async()=>{},ensureWgpuRenderer:async()=>events.push("renderer"),verifyLiveWgpuActivationV1:async()=>{if(old!==replacement)throw Error("WGPU activation artifact differs: "+vector.plugin);},retryRequiredActivationV1,WGPU_RENDERER:"renderer"};
 const serve=new Function(...Object.keys(bindings),code)(...Object.values(bindings));
 await expect(serve("/workspace",{control:{signal:new AbortController().signal}},vector.variant,"prototype",false,{componentIds:ids,generated:[],hostId:vector.plugin,freshLane:false,strategy:"grouped"})).rejects.toThrow("WGPU activation artifact differs: "+vector.plugin);
 expect(events).not.toContain("serve");
});

test("React extension guard rejects replaced bytes, while WGPU mounts direct roots",async()=>{
 const accepted=await verifyCommittedExtensionV1({artifactSha256:old},undefined,async()=>replacement,async()=>true);expect(accepted).toBe(false);
 let code=0,ended="",next=false;const response={statusCode:0,setHeader(){},end(text?:string){code=this.statusCode;ended=text??"";},once(){}};
 const guard=createExtensionRouteGuardV1({extensionRoute:"/extensions",moduleRoute:"/modules",installRoot:"/extensions-root",moduleRoot:"/modules-root",directories:new Map([["flow",vector.plugin]])},createExtensionPublicationGateV1(),async()=>accepted);
 await guard({url:"/extensions/flow/bridge.js"},response,()=>{next=true;});expect([code,ended,next]).toEqual([503,"Extension generation is not committed",false]);
 const mounts=new Map(wgpuBrowserMounts({workspace:"/workspace",root:"/server",profile:"prototype",catalog:{version:1,targets:[],hosts:[],playgrounds:[]},moduleRoot:"/modules-root",compilerRoot:"/compiler",extensionRoot:"/extensions-root",capturedFontsRoot:"/fonts",bootRoot:"/boot",libraryRoot:"/library",workerRoot:"/worker",reloadFile:"/receipt",assets:[],assetServeMode:"serve"} as never));
 expect([...mounts.values()]).toContain("/modules-root");expect([...mounts.values()]).toContain("/extensions-root");
 const source=readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🟦️.ts"),"utf8");expect(source).not.toContain("createExtensionRouteGuardV1");expect(source).toContain("root === options.compilerRoot || root === options.capturedFontsRoot");
});


test("pre-listen verifier checks actual module, font and extension bytes",async()=>{
 const inventory=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"));
 const identity=await import(resolve(base,"🔖️identity/🟦️.ts"));
 const readiness=await import(resolve(base,"📥️installation/🪪️readiness/🟦️.ts"));
 const store=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts"));
 const deployment=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts"));
 const preview="🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim",shard="🧵️shard",fontName="🔤️guestslim-typst-fonts.bin",root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"wgpu-check-")),modules=join(root,"modules"),runtime=join(root,"runtime"),fontRoot=join(root,"fonts"),flow=join(modules,"flow"),ext=join(modules,"ext"),installed=join(runtime,"extensions/ext");
 const make=(path:string,data:string)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,data);};
 try{
  make(join(flow,"🌉️bridge.js"),"flow A");make(join(ext,"🌉️bridge.js"),"extension A");make(join(installed,"🌉️bridge.js"),"extension A");make(join(modules,preview,"shim.js"),"support A");make(join(modules,shard,"worker.js"),"worker A");make(join(fontRoot,fontName),"font A");
  const support=await identity.activationFilesDigest(new Map([[join(preview,"shim.js"),join(modules,preview,"shim.js")],[join(shard,"worker.js"),join(modules,shard,"worker.js")],[fontName,join(fontRoot,fontName)]]));
  const row=async(id:string,path:string)=>({pluginId:id,artifactSha256:hash(support+await identity.activationFilesDigest(inventory.artifactFiles(path))),rebuiltAt:1});
  const flowRow=await row("flow",flow),extRow=await row("ext",ext),receipt={variant:vector.variant,profile:"prototype",plugins:[flowRow,extRow]};
  make(join(installed,store.EXTENSION_INSTALL_META),JSON.stringify({extensionId:"ext",directoryName:"ext",moduleUrl:`${deployment.MODULE_EXTENSION_ROUTE}/ext/${deployment.MODULE_BRIDGE_FILE}`,packageHash:extRow.artifactSha256,installedAt:1}));
  const owner=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"),source=readFileSync(owner,"utf8"),file=ts.createSourceFile("playground.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="verifyLiveWgpuActivationV1");expect(node).toBeDefined();
  const text=node!.getText(file).replace("export async function","async function").replace(/await import\([^)]*\)/g,"await Promise.resolve(ports)"),code=ts.transpileModule(text+";return verifyLiveWgpuActivationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,control={signal:new AbortController().signal};let rechecks=0;
  const entries=[{pluginId:"flow",directoryName:"flow",cratePath:"flow-crate",role:"plugin"},{pluginId:"ext",directoryName:"ext",cratePath:"ext-crate",role:"extension"}];
  const ports={createHash,artifactFiles:inventory.artifactFiles,readArtifactBytesV1:inventory.readArtifactBytesV1,activationFilesDigest:identity.activationFilesDigest,...readiness,EXTENSION_INSTALL_META:store.EXTENSION_INSTALL_META,MODULE_EXTENSION_ROUTE:deployment.MODULE_EXTENSION_ROUTE,MODULE_BRIDGE_FILE:deployment.MODULE_BRIDGE_FILE,componentModuleOwnerV1:(path:string)=>"owner:"+path,stagedComponentFacts:(_m:string,id:string)=>({pluginId:id,kind:"prepared"}),artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:8589934592,maximumManifestBytes:1048576,maximumFiles:16384}}}},frameworkOsViteArtifactInputsV1:()=>[{version:1,path:fontRoot,owner:"font",maximumBytes:10000,maximumFiles:16}],withRepositoryCacheStoreV1:async(_w:any,_p:any,_i:any,_c:any,body:any)=>body({storage:{},control},control),withRepositoryArtifactGroupV1:async(options:any,body:any)=>body(options.requests),withRepositoryArtifactGroupTaskV1:async(requests:any,_i:any,body:any)=>body({control,artifacts:requests.map((r:any)=>({path:r.path,files:[...inventory.artifactFiles(r.path).keys()]})),recheck:async()=>{rechecks++;}})};
  const bindings={ports,join,readFileSync,PREVIEW2_VENDOR_RELATIVE:preview,MODULE_SHARD_DIRECTORY:shard,FONT_ASSET:fontName,builtPluginModulesRootIn:()=>modules,developmentRuntimeRoot:()=>runtime,runtimeCatalogBuildInventoryV1:()=>({plugins:[entries[0]],extensions:[entries[1]],moduleDirectories:[]}),repositoryCachePartitionRootDataV1:()=>root,fontAssetPublicationRootV1:()=>fontRoot,scriptCompilerAdmissionControlV1:()=>control,readActivationReceipt:()=>receipt,playgroundActivationRequiredV1,preparedComponentVerdict:(x:any)=>x,requireBootVerdictsV1,moduleDirectoryName:(id:string)=>id};
  const verify=new Function(...Object.keys(bindings),code)(...Object.values(bindings)),ids=new Set(["flow","ext"]);
  await verify(root,{},vector.variant,"prototype",ids);expect(rechecks).toBe(1);
  make(join(flow,"🌉️bridge.js"),"flow B");await expect(verify(root,{},vector.variant,"prototype",ids)).rejects.toThrow("WGPU activation artifact differs: flow");make(join(flow,"🌉️bridge.js"),"flow A");
  make(join(fontRoot,fontName),"font B");await expect(verify(root,{},vector.variant,"prototype",ids)).rejects.toThrow("WGPU activation artifact differs:");make(join(fontRoot,fontName),"font A");
  make(join(installed,"🌉️bridge.js"),"extension B");await expect(verify(root,{},vector.variant,"prototype",ids)).rejects.toThrow("WGPU extension installation differs: ext");
  make(join(installed,"🌉️bridge.js"),"extension A");make(join(installed,"extra.js"),"unexpected");
  await expect(verify(root,{},vector.variant,"prototype",ids)).rejects.toThrow("WGPU extension roster differs: ext");
 }finally{rmSync(root,{recursive:true,force:true});}
});
