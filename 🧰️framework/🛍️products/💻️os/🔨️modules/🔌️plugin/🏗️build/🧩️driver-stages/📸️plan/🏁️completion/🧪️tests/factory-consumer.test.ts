import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import ts from "typescript";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {verifyInspectedBrowserReceiptV1} from "../../../../../🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import {requireBrowserComponentGroupV1,browserComponentProvenanceV1} from "../🧩️members/🟦️.ts";
import groupSchema from "../🧩️members/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./factory-consumer.json" with {type:"json"};

test("group completion retains and verifies every model and final product",async()=>{
 const source=readFileSync(new URL("../👓️reading/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("reader.ts",source,ts.ScriptTarget.Latest,true);
 const nodes=tree.statements.filter(node=>ts.isVariableStatement(node)&&node.declarationList.declarations.some(row=>["limit","samePin","scopes"].includes(row.name.getText(tree)))||ts.isFunctionDeclaration(node)&&["requireCompletionRosterV1","requirePreparedFactoryCompletionV1","withPreparedBrowserCompletionsV1","withBrowserCompletionsV1"].includes(node.name?.text??""));
 const code=ts.transpileModule(nodes.map(node=>node.getText(tree).replace(/^export /u,"")).join("\n")+";return withPreparedBrowserCompletionsV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:"),hash=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
 const fixtureSchema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["mutation","accepted"],properties:{mutation:{type:"string"},accepted:{type:"boolean"}}}}}};
 try{expect(new Ajv({strict:true}).validate(fixtureSchema,fixture)).toBe(true);
 for(const scenario of fixture.cases){
  const cutDigest="1".repeat(64),control={signal:new AbortController().signal},invocation={},cut={sourceDigest:cutDigest,sourceRoot:"/cut"},row={pluginId:"fixture",cratePath:"root",directoryName:"fixture"},roster={plugin:"fixture",owner:{name:"root",manifest:"root/Cargo.toml"},shards:["a","b"].map(name=>({package:name,manifest:name+"/Cargo.toml",component:name,apps:[name]}))},files=new Map<string,Uint8Array>(),artifacts=new Map<string,any>(),models=new Map<string,any>(),events:string[]=[];
  const file=(path:string,data:string|Uint8Array)=>files.set(path,Buffer.from(data)),module="/modules/fixture",bytePath="/modules/.r/fixture",completionPath="/modules/.c/fixture",members:any[]=[];
  for(const [index,shard] of roster.shards.entries()){
   const base=shard.package,sourceTreeDigest=String(index+2).repeat(64),receipt={packageId:"semio:fixture",sourceTreeDigest,wasmSha256:String(index+4).repeat(64),provenanceSha256:"9".repeat(64)},raw=JSON.stringify(receipt),transpile=JSON.stringify({profile:"prototype",componentReceiptSha256:hash(raw),rawComponentSha256:receipt.wasmSha256,transpile:{key:{tools:{base}}}}),intentPath="/model/"+base;
   models.set(intentPath,{receipt,descriptor:"/descriptor/"+base+".json",descriptorPack:"/descriptor/"+base+".pack"});artifacts.set(intentPath,{path:intentPath,files:[],control});file("/descriptor/"+base+".json","json-"+base);file("/descriptor/"+base+".pack","pack-"+base);
   file(module+"/"+base+".component.json",raw);file(module+"/"+base+".sources.json",JSON.stringify({sourceTreeDigest}));file(module+"/"+base+".transpile.json",transpile);file(module+"/"+base+".js","js-"+base);
   members.push({component:base,package:base,cratePath:base,modelGeneration:String.fromCharCode(97+index).repeat(24),componentReceiptSha256:hash(raw),transpileReceiptSha256:hash(transpile)});
  }
  file(module+"/🔣️.json","merged-json");file(module+"/🛂️.descriptor.semio","merged-pack");file(module+"/bridge.js","canonical-bridge");
  const completion={version:1,sourceCutDigest:cutDigest,plugin:"fixture",profile:"prototype",descriptorSha256:hash("merged-pack"),browserReceiptSha256:"0".repeat(64),members},browserFiles=[...files.keys()].filter(path=>path.startsWith(module+"/")).map(path=>path.slice(module.length+1)).sort(),identity={owner:"owner:root",plugin:"fixture",package:"root",profile:"prototype",sourceTreeDigest:hash(JSON.stringify(["2".repeat(64),"3".repeat(64)])),provenanceSha256:browserComponentProvenanceV1(completion as any),sourceCutDigest:cutDigest};
  const receipt={version:1,identity,files:browserFiles.map(path=>({path,bytes:files.get(module+"/"+path)!.length,sha256:hash(files.get(module+"/"+path)!)}))},receiptBytes=JSON.stringify(receipt);completion.browserReceiptSha256=hash(receiptBytes);file(bytePath+"/receipt.json",receiptBytes);
  if(scenario.mutation==="wrong-cut")completion.sourceCutDigest="f".repeat(64);if(scenario.mutation==="reordered")completion.members.reverse();
  file(completionPath+"/completion.json",JSON.stringify(completion));
  const fileDigests=Object.fromEntries(browserFiles.map(path=>[path,hash(files.get(module+"/"+path)!)])),fileBytes=Object.fromEntries(browserFiles.map(path=>[path,files.get(module+"/"+path)!.length]));
  artifacts.set(module,{path:module,files:browserFiles,fileDigests,fileBytes,control});artifacts.set(bytePath,{path:bytePath,files:["receipt.json"],control});artifacts.set(completionPath,{path:completionPath,files:["completion.json"],control});
  if(scenario.mutation==="missing-model")artifacts.delete("/model/b");if(scenario.mutation==="changed-component")file(module+"/a.component.json","bad");if(scenario.mutation==="changed-transpile")file(module+"/a.transpile.json","{}");if(scenario.mutation==="changed-descriptor")file(module+"/🔣️.json","bad");if(scenario.mutation==="changed-bridge")file(module+"/bridge.js","bad");if(scenario.mutation==="changed-byte-receipt")file(bytePath+"/receipt.json","{}");
  let reads=0;
  const ports={createHash,join,resolve,groupSchema,validateJsonSchemaSubset,requireBrowserComponentGroupV1,browserComponentProvenanceV1,requirePreparedComponentCutV1:()=>cut,requirePreparedPrototypeComponentV1:()=>undefined,requirePreparedComponentFactoryRostersV1:async()=>[roster],requirePreparedComponentCutPlanV1:()=>({passes:[{packages:roster.shards.map(shard=>({name:shard.package,manifest:"/workspace/"+shard.manifest}))}]}),componentStageTargetV1:()=>({pluginId:"fixture",cratePath:"root",packageName:"root",packageId:"semio:fixture",directoryName:"fixture"}),builtPluginModulesRootIn:()=>"/modules",sourceCutProductsRootV1:()=>"/products",componentModuleOwnerV1:(id:string)=>"owner:"+id,componentModelRequestV1:(_:string,intent:any)=>({version:1,path:"/model/"+intent.cratePath,owner:"model",maximumBytes:1000,maximumFiles:5}),artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:10000,maximumFiles:100}}}},readArtifactBytesV1:async(path:string)=>{const bytes=files.get(path);if(!bytes)throw Error("missing "+path);if(path.endsWith("completion.json")&&++reads>1&&scenario.mutation==="changed-completion")return Buffer.from("changed");return bytes;},readRetainedComponentModelV1:async(_:any,artifact:any)=>models.get(artifact.path),encodeComponentReceiptV1:JSON.stringify,parseComponentSourcesV1:JSON.parse,admitTranspileReceiptV1:(v:any)=>v,verifyPublishedCoresV1:()=>events.push("cores"),browserFactoryReceiptFileV1:(base:string)=>base+".component.json",combineComponentDescriptorPairsV1:()=>({jsonBytes:Buffer.from("merged-json"),packBytes:Buffer.from("merged-pack")}),MODULE_BRIDGE_FILE:"bridge.js",pluginComponentBridgeSource:()=>"canonical-bridge",verifyInspectedBrowserReceiptV1,withRepositoryCacheStoreV1:async(_w:any,_p:any,_i:any,_c:any,body:any)=>body({root:"/products",storage:{},control},control),withRepositoryArtifactGroupV1:async(_:any,body:any)=>{events.push("open");return body({});},withRepositoryArtifactGroupTaskV1:async(_g:any,_i:any,body:any)=>body({artifacts:[...artifacts.values()],control,recheck:async()=>events.push("recheck")})};
  const run=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true;
  try{await run("/workspace",invocation,control,{},[row],async()=>events.push("consumer"));}catch(error){accepted=false;if(scenario.mutation==="none")throw error;}
  const oracle=Boolean(db.query("select ?1 = 'none'").values(scenario.mutation)[0]![0]);expect(accepted,scenario.mutation).toBe(oracle);expect(oracle).toBe(scenario.accepted);if(oracle){expect(events.filter(e=>e==="cores")).toHaveLength(2);expect(events.indexOf("consumer")).toBeGreaterThan(events.indexOf("recheck"));}else expect(events).not.toContain("consumer");
 }
 }finally{db.close();}
});
