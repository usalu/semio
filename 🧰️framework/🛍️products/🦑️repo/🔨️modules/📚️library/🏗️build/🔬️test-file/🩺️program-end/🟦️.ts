import schema from "./🔣️.json" with {type:"json"};
import {testFileFailuresV1} from "../🩻️failures/🟦️.ts";

const policy=schema.definitions.Policy.const,ANSI=/\u001b\[[0-9;]*m/gu,DIAGNOSTIC=new RegExp(policy.diagnostics.join("|"),"mu");

/** 🔚️ How the program of one test file ended: its route mode, whether its exit status is its verdict (`freeform`), the counts and output of the run, its exit code and signal, and whether its budget ran out. */
export type TestFileProgramEndV1=Readonly<{mode:string;freeform:boolean;counts?:Readonly<{pass:number;fail:number}>;output:string;exitCode:number|null;signal:string|null;expired:boolean}>;

/** ⚖️ Whether the program gave a test result, so that its failure is a verdict about the tests; without one it is a fault of the machine or the runner.
 * @see ./🔣️.json */
export function testFileProgramReportedV1(end:TestFileProgramEndV1):boolean{
 if(end.expired||end.counts!==undefined)return true;
 const text=end.output.replace(ANSI,"");
 if(testFileFailuresV1(end.mode,text)!==undefined||DIAGNOSTIC.test(text))return true;
 return end.freeform&&end.signal===null&&end.exitCode!==null&&text.split("\n").some(line=>line.trim()!==""&&!policy.frameLines.some(frame=>line.startsWith(frame)));
}

/** ⛔️ The count of programs without a result a worker keeps: how many in a row, the last one, and until when it takes no test file. */
export type TestFileProgramHoldV1=Readonly<{count:number;lastAtMs:number;untilMs:number}>;

/** 🧮️ The hold after one more run: a result clears the count (a running hold stays to its end), a fault counts while the last one is inside the window, and the limit starts the hold.
 * @see ./🔣️.json */
export function testFileProgramHoldV1(before:TestFileProgramHoldV1|undefined,fault:boolean,nowMs:number):TestFileProgramHoldV1{
 if(!fault)return Object.freeze({count:0,lastAtMs:before?.lastAtMs??0,untilMs:before?.untilMs??0});
 const count=(before!==undefined&&nowMs-before.lastAtMs<=policy.windowSeconds*1000?before.count:0)+1,held=count>=policy.faults;
 return Object.freeze({count:held?0:count,lastAtMs:nowMs,untilMs:held?nowMs+policy.holdSeconds*1000:before?.untilMs??0});
}

/** 🗂️ The hold of one worker process: `record` takes the outcome of a run, `held` says for how many seconds more it takes no test file. */
export function createTestFileProgramHoldV1(now:()=>number=Date.now):Readonly<{record:(fault:boolean)=>void;held:()=>number}>{
 let state:TestFileProgramHoldV1|undefined;
 return Object.freeze({record(fault:boolean):void{state=testFileProgramHoldV1(state,fault,now());},held:():number=>Math.max(0,Math.ceil(((state?.untilMs??0)-now())/1000))});
}

/** 🧾️ What the JSON verdict of `repo test-file` says about a run that did not exit 0: `failed` (a row names a failed file), else `no-result`, with the rows that explain it; `faulted` when a test program itself ended without a result (or no verdict was written at all), as opposed to a file that only could not run here (capacity, an unmet need).
 * @see ./🔣️.json */
export function testFileVerdictKindV1(result:unknown):Readonly<{kind:"failed"|"no-result";faulted:boolean;shown:string;detail:string}>{
 type Row=Readonly<{file?:unknown;status?:unknown;notRun?:unknown;error?:unknown;tail?:unknown;unverified?:unknown}>;
 const files=(result as {files?:unknown}|undefined)?.files,rows:readonly Row[]=Array.isArray(files)?files:[];
 const open=rows.filter(row=>row.status==="failed"||row.status==="not-run"||row.unverified!==undefined),text=(value:unknown):string=>typeof value==="string"?value:"";
 return Object.freeze({kind:rows.some(row=>row.status==="failed")?"failed":"no-result",faulted:!Array.isArray(files)||rows.some(row=>row.notRun==="fault"),shown:open.map(row=>`${text(row.file)}: ${text(row.error)}\n${text(row.tail)}`).join("\n"),detail:text(open.find(row=>text(row.error)!=="")?.error).slice(0,400)});
}
