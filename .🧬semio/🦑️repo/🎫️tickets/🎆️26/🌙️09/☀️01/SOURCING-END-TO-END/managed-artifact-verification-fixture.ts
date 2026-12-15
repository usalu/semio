import {mock} from "bun:test";
import {strict as assert} from "node:assert";
import {Database} from "bun:sqlite";
import {join} from "node:path";
const root=process.cwd(),activation=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation"),plugin=join(activation,"../../🔌️plugin"),source=join(import.meta.dir,"sourcing-acceptance-source.ts"),lease={pid:42},receipt={plugins:[{pluginId:"sourcing",sourceContentSha256:"a".repeat(64),artifactSha256:"b".repeat(64)}]},layout={activation:"/activation",modules:"/modules"};
let fault="",held=false,checks=0;
mock.module(source,()=>({withSourcingAcceptanceSourceV1:async(_root:unknown,_cut:unknown,body:Function)=>{held=true;try{return await body({sourceRoot:"/cut",ingressSha256:"c".repeat(64)});}finally{held=false;}}}));
mock.module(join(activation,"🟦️.ts"),()=>({readActivationReceipt:()=>fault==="receipt"?{}:receipt,preparedComponentVerdict:()=>({kind:fault==="stale"?"stale":"prepared"})}));
mock.module(join(activation,"🔍️freshness/🟦️.ts"),()=>({stagedComponentFacts:()=>({})}));
mock.module(join(activation,"🔖️identity/🟦️.ts"),()=>({activationComponentDigestV1:async()=>fault==="bytes"?"x":receipt.plugins[0]!.artifactSha256}));
mock.module(join(plugin,"📇️registry/📦️deployment/🟦️.ts"),()=>({moduleDirectoryName:(id:string)=>id}));
mock.module(join(plugin,"📇️registry/📖️catalog-view/🟦️.ts"),()=>({runtimeCatalogBuildInventoryV1:()=>({moduleDirectories:{}})}));
mock.module(join(activation,"🪪️instance/🟦️.ts"),()=>({readServeInstanceLeaseV1:()=>{checks++;return fault==="lease"&&checks>1?{}:lease;}}));
{const {managedArtifactVerifier}=await import("./managed-artifact-verification.ts"),db=new Database(":memory:");try{for(const name of ["none","lease","receipt","stale","bytes","root"]){fault=name;checks=0;let accepted=true;try{const verify=managedArtifactVerifier(root,undefined,layout as never,lease as never,receipt as never,name==="root"?"/other":"/cut");assert.equal(await verify(),"c".repeat(64));}catch{accepted=false;}assert.equal(accepted,Boolean(db.query("select ? = 'none'").values(name)[0]![0]));assert.equal(held,false);}}finally{db.close();}}
