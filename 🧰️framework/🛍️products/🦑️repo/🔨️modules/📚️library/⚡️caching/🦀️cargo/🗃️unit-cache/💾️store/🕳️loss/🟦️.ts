/** 🕳️ Why an entry of a unit cache is dropped, and the record every pruning pass leaves about it: the entry, the object it missed (and whether a second look finds it), the store that was asked and the room it had. The native pruner writes the same record.
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧽️prune/🦀️.rs
 * @see ../🧪️tests/🕳️losses/🟦️.ts */
import {closeSync,fstatSync,openSync,readSync,statfsSync} from "node:fs";
import {join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {appendUnitHistoryV1} from "../history.ts";

const policy=schema.definitions.Policy.const,DIGEST=/^[0-9a-f]{64}$/u,EXAMPLES=schema.definitions.LossPass.properties.losses.maxItems,TAIL=4096;

/** 🕳️ Why one entry goes: `unreadable` (no JSON), `malformed` (no list of output digests, or a reference that is no digest) or `missing` (the first absent object and the role that names it). */
export type LossCauseV1=Readonly<{cause:"unreadable"|"malformed"|"missing";role:"output"|"stdout"|"stderr"|null;digest:string|null}>;
/** 🕳️ One dropped entry: its path below the cache root, the cause and whether the missed object is there on a second look. */
export type LossV1=LossCauseV1&Readonly<{entry:string;again:boolean}>;

/** ⚖️ Pure rule, shared with the native pruner through its vectors: why a parsed entry goes, `null` when every object it names is there. */
export function lossCauseV1(value:unknown,has:(digest:string)=>boolean):LossCauseV1|null{
 const none:LossCauseV1={cause:"malformed",role:null,digest:null},entry=value as {outputs?:unknown;stdout?:unknown;stderr?:unknown}|null,outputs=entry?.outputs;
 if(!Array.isArray(outputs))return none;
 const references:Array<readonly["output"|"stdout"|"stderr",unknown]>=outputs.map(row=>["output",(row as {sha256?:unknown}|null)?.sha256] as const);
 for(const role of["stdout","stderr"] as const)if(typeof entry![role]==="string")references.push([role,entry![role]]);
 if(references.some(([,digest])=>typeof digest!=="string"||!DIGEST.test(digest)))return none;
 for(const[role,digest] of references)if(!has(digest as string))return{cause:"missing",role,digest:digest as string};
 return null;
}

function lastCollection(store:string):{capBytes:number|null;reserveBytes:number|null}{
 let fd:number|undefined;
 try{
  fd=openSync(join(store,"v1","guard-collections.jsonl"),"r");const size=fstatSync(fd).size,buffer=Buffer.alloc(Math.min(size,TAIL));readSync(fd,buffer,0,buffer.length,size-buffer.length);
  const row=JSON.parse(buffer.toString("utf8").trimEnd().split("\n").at(-1)!) as {capBytes?:unknown;reserveBytes?:unknown},number=(value:unknown)=>Number.isSafeInteger(value)?value as number:null;
  return{capBytes:number(row.capBytes),reserveBytes:number(row.reserveBytes)};
 }catch{return{capBytes:null,reserveBytes:null};}
 finally{if(fd!==undefined)closeSync(fd);}
}

/** 📝️ Appends the record of one pass to the bounded loss log of the cache root; a pass that dropped nothing writes nothing. Best effort, never throws. */
export function recordLossesV1(root:string,store:string,removed:number,losses:readonly LossV1[]):void{
 if(removed<=0)return;
 try{
  let freeBytes:number|null=null;try{const space=statfsSync(store);freeBytes=space.bavail*space.bsize;}catch{}
  appendUnitHistoryV1(join(root,policy.layout.lookups,policy.losses.file),JSON.stringify({version:1,atMs:Date.now(),pid:process.pid,pruner:"script",store,freeBytes,...lastCollection(store),removed,losses:losses.slice(0,EXAMPLES)}));
 }catch{}
}
