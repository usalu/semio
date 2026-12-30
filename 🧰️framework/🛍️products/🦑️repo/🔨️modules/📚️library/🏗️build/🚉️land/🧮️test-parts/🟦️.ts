/** 🧮️ Which tests a landing runs and in what portions: every declared one, the nearest affected ones up to the limit of one selection, in parts; the rest is named, never silently left out.
 * @see ../🔬️gates/🟦️.ts @see ../🔁️recheck/🟦️.ts @see ../🎭️stage-run/🟦️.ts */
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {readTestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";

/** 🧾️ `run` in order (declared first, then the affected ones nearest first), cut into `parts`; `omitted` are the affected tests above the limit, in the same order. */
export type LandTestPlanV1=Readonly<{run:readonly string[];parts:readonly (readonly string[])[];omitted:readonly string[]}>;

/** 🚧️ How many affected tests one landing runs: the limit of one affected selection. */
export const landAffectedLimitV1=():number=>readTestFilePolicyV1().affected.maximumTests;

/** ✂️ The files in parts of at most `size`. */
export const landTestPartsV1=(files:readonly string[],size:number):readonly (readonly string[])[]=>Object.freeze(Array.from({length:Math.ceil(files.length/size)},(_,at)=>Object.freeze(files.slice(at*size,(at+1)*size))));

/** 🧮️ The plan of one landing: `declared` all of them; of `ranked` (affected tests, nearest first) those not declared, up to `limit`. The gate, the recheck and `repo stage test` all ask here, so a verdict covers exactly what ran. */
export function landTestPlanV1(declared:readonly string[],ranked:readonly string[],limit:number,size:number):LandTestPlanV1{
 const own=new Set(declared),affected=ranked.filter(file=>!own.has(file)),run=Object.freeze([...declared,...affected.slice(0,limit)]);
 return Object.freeze({run,parts:landTestPartsV1(run,size),omitted:Object.freeze(affected.slice(limit))});
}

/** 🖥️ What of a plan this machine runs when no worker takes it: every declared test, and affected ones only until `size` tests in total. */
export const landHubTestsV1=(declared:readonly string[],plan:LandTestPlanV1,size:number):ReadonlySet<string>=>new Set([...declared,...plan.run.slice(declared.length,Math.max(declared.length,size))]);

/** 🗒️ Writes the tests a landing did not run below its cache and answers the file; `why` names the list. */
export function landWriteOmittedV1(cacheDirectory:string,id:string,omitted:readonly string[],why:"limit"|"no-worker"="limit"):string{
 const file=join(cacheDirectory,"omitted-tests",id+(why==="limit"?"":"-no-worker")+".txt");
 mkdirSync(join(cacheDirectory,"omitted-tests"),{recursive:true});
 writeFileSync(file,omitted.join("\n")+"\n");
 return file;
}
