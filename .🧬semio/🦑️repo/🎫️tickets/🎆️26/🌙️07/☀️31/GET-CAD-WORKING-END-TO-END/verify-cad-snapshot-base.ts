import {lstatSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {snapshotBaseV1,snapshotRequireManifestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {snapshotAdvanceV1,snapshotBasePathsV1,snapshotWithBaseLockV1,type SnapshotBaseStateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts";
import {snapshotMissingEntriesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json" with {type:"json"};
import {journalMachineV1,journalSettleV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️change-journal/🟦️.ts";

const root=process.cwd(), signal=AbortSignal.timeout(120_000);
const unavailable=await journalSettleV1(root,process.env);
const store=journalMachineV1(root,process.env)?.store;
if(unavailable!==undefined||store===undefined)throw Error("A settled snapshot journal is required");

const base=await snapshotBaseV1(root), paths=snapshotBasePathsV1(base);
await snapshotWithBaseLockV1(base,async()=>{
 const previous=JSON.parse(readFileSync(paths.state,"utf8")) as SnapshotBaseStateV1;
 if(previous.updating||Date.now()-previous.verifiedAtMs>=policy.incremental.fullVerifySeconds*1000)
  throw Error("A current persistent base is required for a focused repair");
 const entries=Object.keys(snapshotRequireManifestV1(paths.manifest).entries);
 const missing=await snapshotMissingEntriesV1(paths.directory,entries,signal);
 console.log(JSON.stringify({generation:previous.generation,entries:entries.length,missing}));
 if(missing.length===0)return;
 if(missing.length>64)throw Error("The focused repair requires at most 64 missing entries");
 const result=await snapshotAdvanceV1({root,base},{store,extraPaths:missing,signal});
 const current=snapshotRequireManifestV1(paths.manifest).entries;
 for(const path of missing){
  const present=lstatSync(join(paths.directory,path),{throwIfNoEntry:false})!==undefined;
  const live=lstatSync(join(root,path),{throwIfNoEntry:false})!==undefined;
  if(Object.hasOwn(current,path)!==present||present!==live)
   throw Error("Persistent snapshot still disagrees with its manifest: "+path);
 }
 if(!result.consistent)throw Error("The persistent snapshot repair did not settle");
 console.log(JSON.stringify({previous:previous.generation,generation:result.generation,digest:result.digest,verified:missing.length}));
},{signal});
