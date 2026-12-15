import {createHash} from "node:crypto";
import {appendFileSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {OFFLOAD_POLICY_V1,type OffloadReasonV1} from "../📐️policy/🟦️.ts";
import {offloadWitnessPathsV1,planOffloadV1,type OffloadDeclineV1,type OffloadPlanV1} from "../🗺️paths/🟦️.ts";

const verdicts=OFFLOAD_POLICY_V1.verdicts;
type Environment=Readonly<Record<string,string|undefined>>;
/** 🧠️ A decline the memo answered: the same shape as a fresh one, marked so that the recorder counts it once as a memoised answer and does not write the event again. */
export type OffloadMemoisedDeclineV1=OffloadDeclineV1&Readonly<{memoised?:true}>;

/** 🔑️ The key of a verdict: the digest of everything that decides it, so a changed argument, working directory, environment variable, recorded read or a changed size or time of the source, the dependency file or the manifest is a new key and the unit is judged again. Pure but for the stats; `stat` makes it testable. */
export function offloadVerdictKeyV1(input:Readonly<{args:readonly string[];environment:Environment;cwd:string;recorded?:readonly string[];stat?:(path:string)=>string}>):string{
 const stat=input.stat??((path:string)=>{try{const info=statSync(path);return `${info.size}:${info.mtimeMs}`;}catch{return "absent";}});
 const environment=Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined).sort(([left],[right])=>left<right?-1:left>right?1:0);
 const witness=offloadWitnessPathsV1(input.args,input.environment,input.cwd).map(path=>[path,stat(path)]);
 return createHash("sha256").update(JSON.stringify({args:input.args,cwd:input.cwd,environment,recorded:[...input.recorded??[]].sort(),witness})).digest("hex");
}

/** 📖️ The remembered verdict of a key below `directory`, if any and well formed. */
export function readOffloadVerdictV1(directory:string,key:string):OffloadDeclineV1|undefined{
 try{
  const row=JSON.parse(readFileSync(join(directory,key+".json"),"utf8")) as Partial<OffloadDeclineV1>;
  return typeof row.declined==="string"&&typeof row.detail==="string"&&verdicts.reasons.includes(row.declined)?{declined:row.declined as OffloadReasonV1,detail:row.detail}:undefined;
 }catch{return undefined;}
}

/** 💾️ Remembers one verdict atomically and drops the oldest beyond `maximumEntries`; never throws. */
export function writeOffloadVerdictV1(directory:string,key:string,verdict:OffloadDeclineV1,maximumEntries:number=verdicts.maximumEntries):void{
 try{
  mkdirSync(directory,{recursive:true});
  const temporary=join(directory,`${key}.${process.pid}.${Math.random().toString(16).slice(2,8)}.tmp`);
  writeFileSync(temporary,JSON.stringify({declined:verdict.declined,detail:verdict.detail}));renameSync(temporary,join(directory,key+".json"));
  const rows=readdirSync(directory).filter(name=>name.endsWith(".json"));
  if(rows.length<=maximumEntries)return;
  const aged=rows.map(name=>{try{return{name,at:statSync(join(directory,name)).mtimeMs};}catch{return{name,at:0};}}).sort((left,right)=>left.at-right.at);
  for(const row of aged.slice(0,rows.length-maximumEntries))rmSync(join(directory,row.name),{force:true});
 }catch{}
}

/** 🔢️ Counts one answer from the memo (a byte appended to the file `memoised` of the counters directory, atomic across processes); never throws. */
export function countOffloadMemoisedV1(countersDirectory:string):void{
 try{mkdirSync(countersDirectory,{recursive:true});appendFileSync(join(countersDirectory,"memoised"),"1");}catch{}
}

/** 🧠️ The remembered verdict of a unit before anything else is spent on it (no session, no scan), marked as memoised. */
export function recallOffloadVerdictV1(input:Readonly<{args:readonly string[];environment:Environment;cwd:string;recorded?:readonly string[];directory:string|undefined}>):OffloadMemoisedDeclineV1|undefined{
 if(input.directory===undefined)return undefined;
 const known=readOffloadVerdictV1(input.directory,offloadVerdictKeyV1(input));
 return known===undefined?undefined:{...known,memoised:true};
}

/** 🧠️ Plans a unit like `planOffloadV1`, but judges it once: a decline of a listed reason is remembered below `directory` and answered from there, in constant time, while its key holds. A plan is never remembered (it depends on the state of the fleet and the files it ships). */
export function planOffloadMemoisedV1(input:Readonly<{args:readonly string[];environment:Environment;cwd:string;recorded?:readonly string[];directory:string|undefined}>):OffloadPlanV1|OffloadMemoisedDeclineV1{
 const run=()=>planOffloadV1({args:input.args,environment:input.environment,cwd:input.cwd,...input.recorded?{recorded:input.recorded}:{}});
 if(input.directory===undefined)return run();
 const known=recallOffloadVerdictV1(input);
 if(known!==undefined)return known;
 const planned=run();
 if("declined" in planned&&verdicts.reasons.includes(planned.declined))writeOffloadVerdictV1(input.directory,offloadVerdictKeyV1(input),planned);
 return planned;
}
