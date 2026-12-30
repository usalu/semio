import{closeSync,openSync,readSync,statfsSync,fstatSync}from"node:fs";
import{join}from"node:path";
import schema from"../../🧬️schema/🔣️.json" with{type:"json"};
import{appendUnitHistoryV1}from"../history.ts";

export type LossCauseV1=Readonly<{cause:"unreadable"|"malformed"|"missing";role:"output"|"stdout"|"stderr"|null;digest:string|null}>;
export type LossV1=LossCauseV1&Readonly<{entry:string;again:boolean}>;
const malformed=():LossCauseV1=>({cause:"malformed",role:null,digest:null});

/** 🕳️ Classifies missing cached objects using the shared native prune vectors. */
export function lossCauseV1(value:unknown,has:(digest:string)=>boolean):LossCauseV1|null{
 if(!value||typeof value!=="object"||Array.isArray(value))return malformed();
 const row=value as Record<string,unknown>;if(!Array.isArray(row.outputs))return malformed();
 const references:{role:"output"|"stdout"|"stderr";digest:string}[]=[];
 for(const output of row.outputs){if(!output||typeof output!=="object"||Array.isArray(output)||typeof(output as Record<string,unknown>).sha256!=="string")return malformed();references.push({role:"output",digest:(output as{sha256:string}).sha256});}
 for(const role of["stdout","stderr"]as const)if(typeof row[role]==="string")references.push({role,digest:row[role] as string});
 if(references.some(reference=>!/^[0-9a-f]{64}$/u.test(reference.digest)))return malformed();
 const missing=references.find(reference=>!has(reference.digest));return missing?{cause:"missing",...missing}:null;
}

function lastCollection(store:string):Readonly<{capBytes:number|null;reserveBytes:number|null}>{
 let fd:number|undefined;try{fd=openSync(join(store,"v1","guard-collections.jsonl"),"r");const size=fstatSync(fd).size,buffer=Buffer.alloc(Math.min(size,4096));readSync(fd,buffer,0,buffer.length,Math.max(0,size-buffer.length));const row=JSON.parse(buffer.toString("utf8").trimEnd().split("\n").at(-1)??"") as Record<string,unknown>,number=(name:string)=>Number.isSafeInteger(row[name])&&(row[name] as number)>=0?row[name] as number:null;return{capBytes:number("capBytes"),reserveBytes:number("reserveBytes")};}catch{return{capBytes:null,reserveBytes:null};}finally{if(fd!==undefined)closeSync(fd);}
}
/** 🧾️ Appends one bounded prune attribution record without interrupting cache work. */
export function recordLossesV1(root:string,store:string,removed:number,losses:readonly LossV1[]):void{
 if(removed<=0)return;try{let freeBytes:number|null=null;try{const facts=statfsSync(store),free=facts.bavail*facts.bsize;if(Number.isSafeInteger(free)&&free>=0)freeBytes=free;}catch{}const record={version:1,atMs:Date.now(),pid:process.pid,pruner:"script",store,freeBytes,...lastCollection(store),removed,losses:losses.slice(0,16)};appendUnitHistoryV1(join(root,schema.definitions.Policy.const.layout.lookups,schema.definitions.Policy.const.losses.file),JSON.stringify(record));}catch{}
}
