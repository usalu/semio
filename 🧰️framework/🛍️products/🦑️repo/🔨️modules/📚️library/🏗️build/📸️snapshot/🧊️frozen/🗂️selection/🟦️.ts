import {snapshotWorkerReplyV1} from "../../🚪️worker/🟦️.ts";
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";
import schema from "./🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

type SelectedV1=Readonly<{files:number;hashes:ReadonlyMap<string,string|null>;lockfiles:ReadonlyMap<string,string|null>;owned:readonly string[]}>;
const invalid=()=>refuseBuildV1("invalid","snapshot.invalid-snapshot-selection");

function hashes(value:unknown):Map<string,string|null>{
 if(!value||typeof value!=="object"||Array.isArray(value))throw invalid();
 const result=new Map<string,string|null>();
 for(const [name,hash] of Object.entries(value)){
  if(hash!==null&&typeof hash!=="string")throw invalid();
  result.set(name,hash);
 }
 return result;
}

/** 🗂️ Reads selected admitted content hashes, all lock bindings and the writable paths in one native pass. */
export async function snapshotSelectedCutV1(cut:string,paths:readonly string[],ownNames:readonly string[],signal?:AbortSignal):Promise<SelectedV1|undefined>{
 if(paths.length>schema.definitions.Paths.maxItems||ownNames.length>schema.definitions.Paths.maxItems)return undefined;
 const row=await snapshotWorkerReplyV1(schema.definitions.Protocol.const,{version:1,cut,paths,ownNames},signal);
 if(row===undefined)return undefined;
 if(!row||typeof row!=="object"||!("version" in row)||row.version!==1||!("files" in row)||typeof row.files!=="number"||!Number.isSafeInteger(row.files)||row.files<0||!("hashes" in row)||!("lockfiles" in row)||!("owned" in row)||!Array.isArray(row.owned)||!row.owned.every(name=>typeof name==="string"))throw invalid();
 const selected={files:row.files,hashes:hashes(row.hashes),lockfiles:hashes(row.lockfiles),owned:row.owned as string[]};
 profileMarkV1("snapshot.cut.native-selection",JSON.stringify({files:row.files,selected:selected.hashes.size,locks:selected.lockfiles.size,owned:selected.owned.length}));
 return selected;
}
