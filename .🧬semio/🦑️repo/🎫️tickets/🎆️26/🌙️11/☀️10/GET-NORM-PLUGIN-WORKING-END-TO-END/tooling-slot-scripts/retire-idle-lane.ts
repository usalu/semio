/** 🧹️ Retires exactly one named idle lane image through `reclaimIdleLaneImagesForHostFreeV1`, which takes the lane claim and skips a live or held lane; every other lane reports a holder to it. Without --go it only reports. */
const base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane";
const pool=await import(base+"/🏊️pool/🧩️image/🟦️.ts"),lane=await import(base+"/🟦️.ts");
const target=process.argv[2]!,go=process.argv.includes("--go"),root=process.cwd()+"/.cache/b/r/m/u",ports=await pool.laneImagePortsV1(root);
if(ports?.holders===undefined)throw Error("lane image ports with a holder census required");
const held=async(id:string)=>ports.holders!({mountPoint:`${root}/l/${id}`,directory:`${ports.directory}/s/${id}`,image:`${ports.directory}/s/${id}/fixed.dmg`} as never);
console.log(JSON.stringify({target,live:lane.laneLiveV1(lane.lanePathsV1(root,target),Date.now(),undefined,false),idleMinutes:Math.round((Date.now()-lane.laneUsedMsV1(root,target))/60000),hostFreeGiB:ports.hostFreeBytes()/2**30}));
if(go){
 const only={...ports,holders:async(shard:{mountPoint:string})=>shard.mountPoint.endsWith("/"+target)?ports.holders!(shard as never):1};
 console.log("retired",JSON.stringify(await pool.reclaimIdleLaneImagesForHostFreeV1(root,only,Date.now(),Number.MAX_SAFE_INTEGER)));
}
process.exit(0);
