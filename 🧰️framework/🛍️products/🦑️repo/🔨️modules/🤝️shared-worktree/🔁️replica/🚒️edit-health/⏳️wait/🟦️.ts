import{readFileSync}from"node:fs";
import{isAbsolute,join,relative}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import type{EditHealthPolicyV1,EditHealthReachV1,EditHealthRecordV1,EditHealthScopeV1}from"../🟦️.ts";

const policy=schema.definitions.Policy.const;

export type EditHealthWaitV1=Readonly<{root:string;environment:Record<string,string|undefined>;operation:string;paths:readonly string[];scope?:EditHealthScopeV1|(()=>EditHealthScopeV1|undefined|Promise<EditHealthScopeV1|undefined>);languages:readonly string[];say:(line:string)=>void;signal?:AbortSignal;read?:()=>Promise<readonly EditHealthRecordV1[]>;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;limits?:EditHealthPolicyV1}>;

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

const slashed=(path:string):string=>path.split("\\").join("/").replace(/^\.\//u,"").replace(/\/+$/u,"").toLowerCase();
const unsafe=(path:string):boolean=>path===""||path.startsWith("/")||/^[a-z]:/u.test(path)||path.split("/").includes("..");
const parent=(path:string):string=>path.includes("/")?path.slice(0,path.lastIndexOf("/")):"";

/** 🎯️ Whether a broken file can matter to a command that reads `reach`: the file is one it reads, lies below a folder it reads, or sits directly in a folder above them (shared configuration, barrel and index modules); a path that cannot be normalized to the checkout always matters. Paths compare case-insensitively so that Windows and macOS agree with Linux in the safe direction. */
function reachesFileV1(file:string,reach:EditHealthReachV1):boolean{
 const path=slashed(file);
 if(unsafe(path))return true;
 const files=reach.files.map(slashed),directories=reach.directories.map(slashed);
 if(files.includes(path)||directories.some(directory=>path.startsWith(directory+"/")))return true;
 const above=new Set<string>();
 for(const entry of[...files,...directories])for(let at=parent(entry);!above.has(at);at=parent(at)){above.add(at);if(at==="")break;}
 return above.has(parent(path));
}

/** 🎯️ Keeps only the broken lanes a command with the proof `scope` could be affected by: a lane the proof does not cover, a lane whose list of failing files is empty or as long as the record's cap (it may be truncated), and a lane with one reachable or unnormalizable file stay; every other lane is dropped. Without a scope nothing is dropped.
 * @see ../🧪️tests/🟦️.ts */
export function editHealthWithinScopeV1(records:readonly EditHealthRecordV1[],scope:EditHealthScopeV1|undefined,limits:EditHealthPolicyV1=policy):readonly EditHealthRecordV1[]{
 if(scope===undefined)return records;
 return records.map(record=>({...record,lanes:record.lanes.filter(lane=>{
  const reach=scope.lanes[lane.lane];
  return lane.status!=="broken"||reach===undefined||lane.files.length===0||lane.files.length>=limits.maximumFiles||lane.files.some(file=>reachesFileV1(file,reach));
 })}));
}

/** ⏳️ Before a long build, test run, type check or landing starts: waits, bounded and cancellable, while a record of the store states a broken tree (typed wait, one line per breaking origin in the languages asked, naming the files and the editor), then goes on. It goes on at once when the switch variable is `off`, when this process was already waited for (the children of a waited command inherit the marker), when the operation is not a long one, when the machine has no store, and when the store cannot be read.
 * @see ../🧪️tests/🟦️.ts */
export async function waitForHealthyTreeV1(input:EditHealthWaitV1):Promise<"healthy"|"gave-up"|"cancelled"|"skipped">{
 if(input.environment[policy.switchVariable]==="off"||input.environment[policy.waitedVariable]==="1"||!(policy.waitOperations as readonly string[]).includes(input.operation))return"skipped";
 const storeRoot=input.read===undefined?editHealthStoreRootV1(input.root,input.environment):"";
 if(storeRoot===undefined)return"skipped";
 let proof:{value:EditHealthScopeV1|undefined}|undefined;
 const scopeOf=async():Promise<EditHealthScopeV1|undefined>=>{if(proof===undefined){let value:EditHealthScopeV1|undefined;try{value=typeof input.scope==="function"?await input.scope():input.scope;}catch{}proof={value};}return proof.value;};
 try{
  const health=await import("../🟦️.ts"),{setTimeout:pause}=await import("node:timers/promises");
  const within=async(health:typeof import("../🟦️.ts"))=>{
   const records=editHealthWithoutFixesV1(await(input.read??(()=>health.readEditHealthV1(storeRoot)))(),input.root,input.paths);
   return records.some(record=>record.lanes.some(lane=>lane.status==="broken"))?editHealthWithinScopeV1(records,await scopeOf(),input.limits):records;
  };
  return await health.awaitHealthyTreeV1({read:()=>within(health),now:input.now??Date.now,sleep:input.sleep??(async(milliseconds,signal)=>{try{await pause(milliseconds,undefined,signal===undefined?{}:{signal});}catch{}}),say:input.say,languages:input.languages,...input.signal===undefined?{}:{signal:input.signal},...input.limits===undefined?{}:{limits:input.limits}});
 }finally{input.environment[policy.waitedVariable]="1";}
}
