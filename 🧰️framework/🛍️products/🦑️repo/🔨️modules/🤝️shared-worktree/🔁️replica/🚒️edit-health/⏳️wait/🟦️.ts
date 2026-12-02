import{readFileSync}from"node:fs";
import{isAbsolute,join,relative}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import type{EditHealthPolicyV1,EditHealthRecordV1}from"../🟦️.ts";

const policy=schema.definitions.Policy.const;

export type EditHealthWaitV1=Readonly<{root:string;environment:Record<string,string|undefined>;operation:string;paths:readonly string[];languages:readonly string[];say:(line:string)=>void;signal?:AbortSignal;read?:()=>Promise<readonly EditHealthRecordV1[]>;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;limits?:EditHealthPolicyV1}>;

/** ⏳️ The fleet store of this machine: the variable of the environment, else the one `machine.json` of the replica names; `undefined` when this machine has none (then nothing is waited for: local-first). */
export function editHealthStoreRootV1(root:string,environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const given=environment[policy.storeVariable];
 if(given!==undefined&&given!=="")return given;
 try{const machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {storeRoot?:unknown};return typeof machine.storeRoot==="string"?machine.storeRoot:undefined;}catch{return undefined;}
}

const normal=(root:string,path:string):string=>(isAbsolute(path)?relative(root,path):path).split("\\").join("/").replace(/^\.\//u,"").replace(/\/+$/u,"");

/** 🛠️ Removes the lanes whose failing files the caller is about to touch (its arguments name a failing file or a folder of one): a command that works on the fix must not wait for the break it repairs.
 * @see ../🧪️tests/🟦️.ts */
export function editHealthWithoutFixesV1(records:readonly EditHealthRecordV1[],root:string,paths:readonly string[]):readonly EditHealthRecordV1[]{
 const named=paths.map(path=>normal(root,path)).filter(path=>path!=="");
 const fixes=(files:readonly string[]):boolean=>files.some(file=>named.some(path=>file===path||file.startsWith(path+"/")));
 return records.map(record=>({...record,lanes:record.lanes.filter(lane=>!fixes(lane.files))}));
}

/** ⏳️ Before a long build, test run, type check or landing starts: waits, bounded and cancellable, while a record of the store states a broken tree (typed wait, one line per breaking origin in the languages asked, naming the files and the editor), then goes on. It goes on at once when the switch variable is `off`, when this process was already waited for (the children of a waited command inherit the marker), when the operation is not a long one, when the machine has no store, and when the store cannot be read.
 * @see ../🧪️tests/🟦️.ts */
export async function waitForHealthyTreeV1(input:EditHealthWaitV1):Promise<"healthy"|"gave-up"|"cancelled"|"skipped">{
 if(input.environment[policy.switchVariable]==="off"||input.environment[policy.waitedVariable]==="1"||!(policy.waitOperations as readonly string[]).includes(input.operation))return"skipped";
 const storeRoot=input.read===undefined?editHealthStoreRootV1(input.root,input.environment):"";
 if(storeRoot===undefined)return"skipped";
 const health=await import("../🟦️.ts"),{setTimeout:pause}=await import("node:timers/promises");
 const outcome=await health.awaitHealthyTreeV1({read:async()=>editHealthWithoutFixesV1(await(input.read??(()=>health.readEditHealthV1(storeRoot)))(),input.root,input.paths),now:input.now??Date.now,sleep:input.sleep??(async(milliseconds,signal)=>{try{await pause(milliseconds,undefined,signal===undefined?{}:{signal});}catch{}}),say:input.say,languages:input.languages,...input.signal===undefined?{}:{signal:input.signal},...input.limits===undefined?{}:{limits:input.limits}});
 input.environment[policy.waitedVariable]="1";
 return outcome;
}
