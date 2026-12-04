import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
import {performance} from "node:perf_hooks";

const root=process.cwd(),native=process.argv[2]!,runs=Number(process.argv[3]??"3");
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const from=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {readSnapshotPolicyV1,snapshotEffectiveLimitsV1,snapshotEnumerateV1,snapshotFingerprintV1}=await from(build+"/📸️snapshot/🟦️.ts");
const {snapshotNativeFingerprintsV1}=await from(build+"/📸️snapshot/📋️inventory/🟦️.ts");
const heavyMembers=JSON.parse(await readFile(join(root,build,"🚉️land","🔣️.json"),"utf8")).overlay.heavyMembers;
const limits=snapshotEffectiveLimitsV1(root,readSnapshotPolicyV1());
const request={root,roots:limits.roots,rustRoots:limits.rustRoots,excludedSegments:limits.excludedSegments,heavyMembers};
for(let poll=0;poll<runs;poll++){
 let started=performance.now();
 const reference=new Map(Array.from(snapshotEnumerateV1(root,heavyMembers,limits),([path,stat])=>[path,snapshotFingerprintV1(stat)] as const));
 const referenceMs=performance.now()-started;
 started=performance.now();
 const observed=await snapshotNativeFingerprintsV1(request,undefined,undefined,native);
 const nativeMs=performance.now()-started;
 if(!observed)throw Error("Native snapshot worker did not return a complete roster");
 const changes=[];
 for(const [path,stat] of reference)if(observed.get(path)!==stat)changes.push(path);
 for(const path of observed.keys())if(!reference.has(path))changes.push(path);
 console.log(JSON.stringify({referenceMs,nativeMs,referenceFiles:reference.size,nativeFiles:observed.size,changes:changes.length,examples:changes.slice(0,8)}));
}
