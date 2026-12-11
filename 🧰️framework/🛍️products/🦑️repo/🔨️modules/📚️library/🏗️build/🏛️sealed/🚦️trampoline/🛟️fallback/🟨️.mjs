import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {closeSync,openSync,readFileSync} from "node:fs";
import {constants} from "node:os";
import {join} from "node:path";
import schema from "./🔣️.json" with {type:"json"};

const policy=Object.fromEntries(Object.entries(schema.properties).map(([key,value])=>[key,value.const]));
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const read=path=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
const fill=(text,values)=>text.replace(/\{(\w+)\}/gu,(whole,key)=>key in values?String(values[key]):whole);

/** 🛟️ The intact stored generations of the door, newest first: the current pointer, then each previous digest whose receipt names a loader; a generation counts only when its snapshot and loader hash to their names.
 * @see ./🔣️.json the policy, ../🟦️.ts the trampoline that runs the same store normally */
export function storedGenerationsV1(root,options={}){
 const doorEntry=options.doorEntry??policy.doorEntry,directory=join(root,...(options.cacheDirectory??policy.storeDirectory).split("/"),hash(doorEntry).slice(0,policy.entryKeyCharacters)),current=read(join(directory,"current.json")),intact=options.intact??((path,digest)=>{try{return hash(readFileSync(path))===digest;}catch{return false;}});
 if(current?.entry!==doorEntry)return [];
 const rows=[{digest:current.digest,loader:current.loader,rank:0},...(current.previous??[]).map((digest,index)=>({digest,loader:read(join(directory,digest+".seal.json"))?.loader,rank:index+1}))];
 return rows.filter(row=>typeof row.loader==="string"&&intact(join(directory,row.loader+".loader.js"),row.loader)&&intact(join(directory,row.digest+".json"),row.digest)).map(row=>({...row,snapshot:join(directory,row.digest+".json"),loaderFile:join(directory,row.loader+".loader.js")}));
}

/** 🛟️ Runs the command on the newest intact stored generation of the door after the live sealed modules failed to import, says so in English and German, and answers its exit status; with none intact it explains and answers 75 so a caller retries.
 * @see ./🧪️tests/🟦️.ts 
 * @param {{root:any;argv:any;environment:any;error:any;spawnDoor?:any;say?:any;doorEntry?:string;cacheDirectory?:string;generations?:any}} options
 */
export async function runStoredGenerationV1({root,argv,environment,error,spawnDoor=spawnStoredDoorV1,say=text=>process.stderr.write(text),doorEntry=policy.doorEntry,cacheDirectory=policy.storeDirectory,generations=storedGenerationsV1(root,{doorEntry,cacheDirectory})}){
 const reason=String(error?.message??error).replace(/\s+/gu," ").slice(0,200),texts=policy.texts;
 const generation=generations[0];
 if(!generation){say(["en","de"].map(language=>fill(texts[language].none,{reason})).join("\n")+"\n");return policy.unavailableExit;}
 say(["en","de"].map(language=>fill(texts[language].using,{reason,digest:generation.digest.slice(0,12),rank:generation.rank===0?texts[language].current:fill(texts[language].previous,{index:generation.rank})})).join("\n")+"\n");
 return spawnDoor({root,argv,environment,generation});
}

/** 🚀️ Spawns one stored door generation the way the trampoline does: loader file, digest and role first, the snapshot on the fourth descriptor and a start report pipe on the fifth; signals are forwarded. */
export function spawnStoredDoorV1({root,argv,environment,generation}){
 return new Promise(accept=>{
  const snapshot=openSync(generation.snapshot,"r");
  const child=spawn(process.execPath,[generation.loaderFile,generation.digest,policy.doorRole,...argv],{windowsHide:true,stdio:["inherit","inherit","inherit",snapshot,"pipe"],env:{...environment,[policy.rootVariable]:root,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  closeSync(snapshot);
  const forwards=["SIGINT","SIGTERM","SIGHUP"].map(signal=>[signal,()=>{try{child.kill(signal);}catch{}}]);
  for(const[signal,forward] of forwards)process.on(signal,forward);
  child.stdio[4]?.resume();
  const done=code=>{for(const[signal,forward] of forwards)process.off(signal,forward);accept(code);};
  child.once("error",()=>done(policy.unavailableExit));
  child.once("close",(status,signal)=>done(status??(signal?128+(constants.signals[signal]??0):1)));
 });
}
