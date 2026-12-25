import {existsSync,mkdirSync,openSync,readdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import type {LandPolicyV1} from "../🟦️.ts";
import type {LandKeptV1} from "../🔁️recheck/🟦️.ts";

/** 🪞️ The safety net of the narrow recheck: after a landing that kept verdicts, the kept checks run once on workers, and one that fails there switches the narrow mode off.
 * @see ./🧪️tests/🟦️.ts */
export type LandShadowRecordV1=Readonly<{version:1;id:string;gates:readonly string[];tests:readonly string[]}>;
/** 🧾️ One kept check run again: `failed` is a finding, `not-checked` means no worker judged it. */
export type LandShadowRowV1=Readonly<{check:string;verdict:"passed"|"failed"|"not-checked"}>;

const folder=(cacheDirectory:string):string=>join(cacheDirectory,"recheck-shadow");
const finding=(cacheDirectory:string):string=>join(folder(cacheDirectory),"finding.json");
const NO_WORKER=/no worker could take|no ready (?:worker|checkout)|worker-checkout-unavailable|not ready/u;

/** 📐️ The recheck rule in force: a recorded finding switches the narrow mode off whatever the policy says. */
export const landShadowRuleV1=(cacheDirectory:string,rule:LandPolicyV1["recheck"]):LandPolicyV1["recheck"]=>existsSync(finding(cacheDirectory))?{...rule,narrow:false}:rule;

/** 🗺️ The fleet operations that judge the kept checks: one per kept test file, the law files for the suite law. */
export function landShadowRunsV1(record:LandShadowRecordV1,lawTests:readonly string[]):readonly Readonly<{check:string;args:readonly string[]}>[]{
 const files=[...new Set([...record.tests,...record.gates.includes("suite-law")?lawTests:[]])].sort();
 return Object.freeze(files.map(file=>({check:"test:"+file,args:["fleet","run","--on=any","test-file",file]})));
}

/** ⚖️ Judges one run; a kept check had passed, so a failure that a worker reported is a finding. */
export const landShadowVerdictV1=(code:number,output:string):LandShadowRowV1["verdict"]=>code===0?"passed":code===1&&!NO_WORKER.test(output)?"failed":"not-checked";

/** 📝️ Writes what was run next to the record; a failed row is also the finding that switches the narrow mode off. */
export function landShadowSettleV1(cacheDirectory:string,record:LandShadowRecordV1,rows:readonly LandShadowRowV1[]):void{
 mkdirSync(folder(cacheDirectory),{recursive:true});
 const kept=record.gates.filter(gate=>gate!=="suite-law").map(gate=>({check:gate,verdict:"not-checked"} as const));
 writeFileSync(join(folder(cacheDirectory),record.id+".result.json"),JSON.stringify({version:1,id:record.id,rows:[...rows,...kept]},null,1)+"\n");
 if(rows.some(row=>row.verdict==="failed"))writeFileSync(finding(cacheDirectory),JSON.stringify({version:1,id:record.id,failed:rows.filter(row=>row.verdict==="failed")},null,1)+"\n");
}

/** 🚀️ Records what a landing kept and starts the comparison in the background, for the first landings the policy names. */
export function landShadowStartV1(root:string,cacheDirectory:string,id:string,skipped:readonly LandKeptV1[],rule:LandPolicyV1["recheck"],environment:NodeJS.ProcessEnv,start:(command:readonly string[],log:string)=>void=(command,log)=>{const out=openSync(log,"a");Bun.spawn([...command],{cwd:root,env:environment,stdin:"ignore",stdout:out,stderr:out,detached:true}).unref();}):boolean{
 const directory=folder(cacheDirectory);
 mkdirSync(directory,{recursive:true});
 if(!rule.narrow||existsSync(finding(cacheDirectory))||readdirSync(directory).filter(name=>name.endsWith(".record.json")).length>=rule.shadowLandings)return false;
 const record:LandShadowRecordV1={version:1,id,gates:[...new Set(skipped.flatMap(row=>row.gates))].sort(),tests:[...new Set(skipped.flatMap(row=>row.tests))].sort()},path=join(directory,id+".record.json");
 writeFileSync(path,JSON.stringify(record,null,1)+"\n");
 start([process.execPath,join(import.meta.dir,"📜️script.ts"),path,cacheDirectory],join(directory,id+".log"));
 return true;
}
