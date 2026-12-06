/** 📥️ Read and verify the cache publisher's already-issued collection receipt. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),framework=join(root,"🧰️framework/🔨️modules");
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const from=(name:string)=>import(pathToFileURL(join(build,name)).href);
const [{fleetStoreRootV1,readLocalFleetCacheFactsV1},{fleetCollectFilesV1,fleetCollectNamesV1,readFleetCollectResultV1,fleetCollectStateV1},{realFleetCollectSigningV1},{storeGateV1}]=await Promise.all([
 from("🌐️remote-cache/🛰️fleet/🟦️.ts"),from("🧺️fleet-collect/🟦️.ts"),from("🧺️fleet-collect/🔌️real/🟦️.ts"),
 import(pathToFileURL(join(framework,"📁️filesystem/🔌️store-gate/🟦️.ts")).href),
]);
const store=fleetStoreRootV1(root),facts=readLocalFleetCacheFactsV1(root),origin=facts?.facts.publisher.origin;
if(!store||!origin)throw Error("The enrolled cache publisher is required");
await storeGateV1.settle(store);
if(storeGateV1.skip(store))throw Error("Cache publisher's fleet store is unavailable");
const files=fleetCollectFilesV1(store),last=files.read(origin,fleetCollectNamesV1.last);
if(last===undefined)console.log(JSON.stringify({origin,signedResult:null}));
else{
 const hint=JSON.parse(last).result;
 const result=await readFleetCollectResultV1(files,realFleetCollectSigningV1(root,store),{id:hint.id,requester:hint.requester,target:origin});
 const ageSeconds=result===undefined?null:Math.round((Date.now()-result.updatedAtMs)/1000);
 const state=result===undefined?null:fleetCollectStateV1({expiresAtMs:Number.MAX_SAFE_INTEGER,nowMs:Date.now(),result});
 console.log(JSON.stringify({origin,signatureVerified:result!==undefined,ageSeconds,state,id:result?.id,dryRun:result?.dryRun,progress:result?.progress,bytes:result?.bytes,
  classes:result?.classes.map((row:{class:string;state:string;bytes:number;casLock?:unknown})=>({class:row.class,state:row.state,bytes:row.bytes,lock:row.casLock}))}));
}
