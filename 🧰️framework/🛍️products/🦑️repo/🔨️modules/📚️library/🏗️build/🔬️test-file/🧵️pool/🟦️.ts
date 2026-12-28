import {readFileSync} from "node:fs";
import type {TestFilePolicyV1,TestFileRouteV1,TestFileRowV1} from "../🟦️.ts";
import {testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";

/** 🧵️ One file of a pooled run: its position among the files, and the budget in milliseconds its run is funded with once it is admitted. */
export type TestFilePoolJobV1=Readonly<{file:string;index:number;budgetMs:number}>;

/** 📬️ What one finished child run reports: the rows of the file, the output it printed, and its exit code. */
export type TestFilePoolVerdictV1=Readonly<{rows:readonly TestFileRowV1[];output:string;exit:number|null;signal?:string|null}>;

/** 🏁️ How one file ended: it ran (whatever its rows say), exceeded its deadline (naming the running test, when one reported), failed to run, was cancelled while running, or was never started. */
export type TestFilePoolOutcomeV1=
 |Readonly<{kind:"ran";job:TestFilePoolJobV1;verdict:TestFilePoolVerdictV1;seconds:number}>
 |Readonly<{kind:"timeout";job:TestFilePoolJobV1;test:string|undefined;seconds:number;output:string}>
 |Readonly<{kind:"failed";job:TestFilePoolJobV1;error:string;seconds:number}>
 |Readonly<{kind:"cancelled";job:TestFilePoolJobV1;seconds:number}>
 |Readonly<{kind:"not-run";job:TestFilePoolJobV1}>;

/** 🎛️ What a pool touches: the run of one file (which must end its whole process tree when its signal aborts), the probes of its progress, the clock and the timings of its watchdog; tests replace all of them with fakes.
 * @see ../🧬️schema/🔣️.json */
export type TestFilePoolPortsV1=Readonly<{
 run:(job:TestFilePoolJobV1,signal:AbortSignal)=>Promise<TestFilePoolVerdictV1>;
 admitted?:(job:TestFilePoolJobV1)=>boolean;
 currentTest?:(job:TestFilePoolJobV1)=>string|undefined;
 partialOutput?:(job:TestFilePoolJobV1)=>string;
 settled?:(outcome:TestFilePoolOutcomeV1,done:number,total:number)=>void;
 now?:()=>number;
 queueMs:number;
 graceMs:number;
 tickMs:number;
}>;

/** 🔢️ The width of a pooled run: the override of the environment when it is a whole number, else the default of the policy, kept between one and the ceiling of the policy and never above the number of files. A malformed override is ignored. */
export function testFilePoolWidthV1(rules:Pick<TestFilePolicyV1,"pool">,environment:Readonly<Record<string,string|undefined>>,files:number):number{
 const given=environment[rules.pool.variables.jobs],asked=given!==undefined&&/^[0-9]+$/u.test(given)?Number(given):rules.pool.concurrency;
 return Math.max(1,Math.min(asked,rules.pool.maximumConcurrency,Math.max(1,files)));
}

/** 💰️ The jobs of a pooled run: one per distinct file with a host route, in route order, each funded by `budgetOf` (the budget of the file's own run, slack included). */
export function testFilePoolJobsV1(routes:readonly TestFileRouteV1[],budgetOf:(file:string)=>number):readonly TestFilePoolJobV1[]{
 return [...new Set(routes.filter(route=>route.runsOnHost).map(route=>route.file))].map((file,index)=>({file,index,budgetMs:budgetOf(file)}));
}

/** 🩺️ Tells whether a finished child run failed in its setup rather than in its file: it ended with a non-zero exit code, left no verdict and never reported a test (it was never admitted to run one), so the same file may well pass when run by the caller itself. */
export function testFilePoolSetupFaultV1(verdict:TestFilePoolVerdictV1,admitted:boolean):boolean{return verdict.rows.length===0&&typeof verdict.exit==="number"&&verdict.exit!==0&&!admitted;}

/** 🧵️ Runs the jobs through at most `width` concurrent runs, each started the moment a slot frees, so one admission per file stays with the run itself. Outcomes are announced through `settled` as they finish and returned in job order. A watchdog polls every `tickMs`: a run that is not admitted (no progress yet) is given `queueMs` more than one that is, and a run past `budgetMs + graceMs` since its admission has its signal aborted (its tree ended by the run), its running test named, and is reported as a timeout without delaying its siblings; the slot is held until the run has ended or one more grace passed. Aborting `signal` ends every running file and leaves unstarted files not run. */
export async function runTestFilePoolV1(jobs:readonly TestFilePoolJobV1[],width:number,ports:TestFilePoolPortsV1,signal?:AbortSignal):Promise<readonly TestFilePoolOutcomeV1[]>{
 const now=ports.now??Date.now,outcomes:(TestFilePoolOutcomeV1|undefined)[]=jobs.map(()=>undefined);
 let cursor=0,done=0;
 const one=async(job:TestFilePoolJobV1):Promise<TestFilePoolOutcomeV1>=>{
  const started=now(),control=new AbortController(),merged=signal===undefined?control.signal:AbortSignal.any([signal,control.signal]),seconds=()=>Math.round((now()-started)/100)/10;
  let admittedAt:number|undefined,timeout:{test:string|undefined;output:string}|undefined,timer:ReturnType<typeof setInterval>|undefined;
  const running=ports.run(job,merged).then((verdict):TestFilePoolOutcomeV1=>({kind:"ran",job,verdict,seconds:seconds()}),(error:unknown):TestFilePoolOutcomeV1=>merged.aborted&&timeout===undefined?{kind:"cancelled",job,seconds:seconds()}:{kind:"failed",job,error:String(error instanceof Error?error.message:error),seconds:seconds()});
  const expired=new Promise<"timeout">(resolve=>{
   timer=setInterval(()=>{
    const at=now();
    if(admittedAt===undefined&&ports.admitted?.(job))admittedAt=at;
    const limit=(admittedAt??started+ports.queueMs)+job.budgetMs+ports.graceMs;
    if(at<=limit||merged.aborted)return;
    timeout={test:ports.currentTest?.(job),output:ports.partialOutput?.(job)??""};
    control.abort(Error("deadline"));
    resolve("timeout");
   },ports.tickMs);
  });
  const first=await Promise.race([running,expired]);
  if(first!=="timeout"){clearInterval(timer);return first;}
  let pause:ReturnType<typeof setTimeout>|undefined;
  await Promise.race([running,new Promise<void>(resolve=>{pause=setTimeout(resolve,ports.graceMs);})]);
  clearTimeout(pause);clearInterval(timer);
  return {kind:"timeout",job,test:timeout!.test,seconds:seconds(),output:timeout!.output};
 };
 const lane=async():Promise<void>=>{
  for(;;){
   if(signal?.aborted)return;
   const at=cursor++,job=jobs[at];
   if(job===undefined)return;
   const outcome=await one(job);
   outcomes[at]=outcome;done++;
   ports.settled?.(outcome,done,jobs.length);
  }
 };
 await Promise.all(Array.from({length:Math.max(1,Math.min(width,jobs.length))},lane));
 return jobs.map((job,at)=>outcomes[at]??{kind:"not-run",job});
}

/** 🧾️ The rows of one outcome for the result document of the run: the rows the child reported, or one failed row naming the deadline and the running test, the failure, the cancellation, or the file never started; `identity` carries the file's route so every row names its mode, table and suite. */
export function testFilePoolRowsV1(outcome:TestFilePoolOutcomeV1,identity:Pick<TestFileRowV1,"file"|"mode"|"table"|"suite">,language:TestFileLanguageV1,limit:number,tail:(output:string)=>string):readonly TestFileRowV1[]{
 switch(outcome.kind){
  case "ran":
   if(outcome.verdict.rows.length>0)return outcome.verdict.rows;
   return [{...identity,status:"not-run",notRun:"fault",fault:{exitCode:typeof outcome.verdict.exit==="number"?outcome.verdict.exit:null,signal:outcome.verdict.signal??null},seconds:outcome.seconds,error:testFileTextV1(language,"run.pool-no-verdict",{file:identity.file,exit:String(outcome.verdict.signal??outcome.verdict.exit)}).slice(0,limit),tail:tail(outcome.verdict.output)}];
  case "timeout":return [{...identity,status:"failed",seconds:outcome.seconds,error:testFileTextV1(language,"run.pool-timeout",{file:identity.file,seconds:Math.ceil(outcome.job.budgetMs/1000),test:outcome.test??testFileTextV1(language,"run.pool-test-unknown")}).slice(0,limit),tail:tail(outcome.output)}];
  case "failed":return [{...identity,status:"not-run",notRun:"fault",fault:{exitCode:null,signal:null},seconds:outcome.seconds,error:outcome.error.slice(0,limit)}];
  case "cancelled":return [{...identity,status:"not-run",seconds:outcome.seconds}];
  case "not-run":return [{...identity,status:"not-run",seconds:0}];
 }
}

/** 📍️ The full name of the test a run reports as running in its progress file, or nothing when the file is missing or empty (no test is running, the run has not started, or the runner reports no progress). */
export function testFileRunningTestV1(progressFile:string):string|undefined{
 try{const name=readFileSync(progressFile,"utf8").trim();return name===""?undefined:name;}catch{return undefined;}
}
