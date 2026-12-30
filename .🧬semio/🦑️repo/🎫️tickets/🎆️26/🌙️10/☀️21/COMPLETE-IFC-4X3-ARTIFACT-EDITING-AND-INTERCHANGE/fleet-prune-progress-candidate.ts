import type { FleetInstallIndexV1, FleetInstallManifestV1, FleetInstallRequestV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts";

/** 📊️ Counts completed work; a progress callback may request cancellation through the original owner. */
export type PruneProgress = Readonly<{phase:"index"|"blob"|"done"; indices:number; indicesTotal:number; blobs:number; removed:number}>;
export type PruneOwner = Readonly<{check:FleetInstallRequestV1["check"]; progress?:(value:PruneProgress)=>void|Promise<void>}>;
export type BlobCandidate = Readonly<{name:string;mtimeMs:number}>;
export type PrunePort = Readonly<{
  index:(manifest:FleetInstallManifestV1)=>Promise<FleetInstallIndexV1|undefined>;
  blobs:()=>AsyncIterable<BlobCandidate>;
  remove:(blob:BlobCandidate)=>Promise<void>;
}>;

/** 🧹️ Candidate for the existing verified-kept-index and serial stale-blob portion only. */
export async function pruneKeptAndBlobs(kept:readonly FleetInstallManifestV1[], now:number, port:PrunePort, owner:PruneOwner):Promise<number>{
  const referenced=new Set<string>(); let indices=0,blobs=0,removed=0;
  const emit=async(phase:PruneProgress["phase"])=>{owner.check();await owner.progress?.({phase,indices,indicesTotal:kept.length,blobs,removed});owner.check();};
  await emit("index");
  for(const manifest of kept){
    owner.check();const index=await port.index(manifest);owner.check();
    if(index===undefined)return removed;
    referenced.add(manifest.index.sha256);
    for(const unit of index.units){owner.check();referenced.add(unit.sha256);}
    indices++;await emit("index");
  }
  await emit("blob");
  for await(const blob of port.blobs()){
    owner.check();blobs++;
    if(!referenced.has(blob.name)&&now-blob.mtimeMs>3_600_000){owner.check();await port.remove(blob);owner.check();removed++;}
    if(blobs%128===0)await emit("blob");
  }
  await emit("done");return removed;
}

/** 🛡️ Optional maintenance keeps its old error behavior while original-owner cancellation escapes. */
export async function optionalPrune(action:()=>Promise<unknown>,owner:PruneOwner):Promise<void>{
  try{owner.check();await action();owner.check();}catch{owner.check();}
}
