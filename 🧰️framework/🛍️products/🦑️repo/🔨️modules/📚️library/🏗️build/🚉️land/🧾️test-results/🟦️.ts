import {basename,dirname} from "node:path";
import {testFileLooseFailureV1} from "../../🔬️test-file/🩻️failures/🟦️.ts";
import {missingPinnedToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🔎️missing/🟦️.ts";
import {readLandPolicyV1,type LandPolicyV1} from "../🟦️.ts";

/** 🧪️ The outcome of a test run: the lines to show and, per failing file, the names of its failing tests (empty when the file failed without naming one, then `detail` holds the tail of its output). `bound` marks a failure caused by the live workspace binding of the file. */
export type LandTestFailureV1=Readonly<{file:string;names:readonly string[];detail:string;bound?:boolean;timedOut?:readonly string[]}>;
/** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor failed. */
export type LandNotVerifiedV1=Readonly<{file:string;missing:string;fault?:boolean;banned?:boolean;unanswered?:boolean}>;
/** ⏱️ A test file that did not run because its wait for a capacity grant outlasted the declared bound (stopped by the gate, or reported not run by `repo test-file`); `holder` is the wait line it printed (who it was waiting behind). It is not a failure: no test ran. */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;

/** 🧾️ The names of the failing tests in a runner output: every `(fail) <name>` line, timing removed, each name once, sorted; an error outside every test, such as a file that does not load, counts under a name of its own. */
export function landFailedTestNamesV1(output:string):readonly string[]{
 const loose=testFileLooseFailureV1(output);
 return Object.freeze([...new Set([...[...output.matchAll(/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/gmu)].map(match=>match[1]!.trim()).filter(name=>name!==""&&name!=="(unnamed)"),...loose===undefined?[]:[loose.name]])].sort());
}

/** 🔢️ How many cases of a run passed, failed and were skipped. */
export type LandTestCountsV1=Readonly<{passed:number;failed:number;skipped:number}>;
/** 🔢️ The counted cases of the rows of a result document, `undefined` when no row counts. */
export function landTestCountsV1(result:unknown):LandTestCountsV1|undefined{
 const rows=(result as {files?:readonly {pass?:number;fail?:number;skip?:number}[]}|undefined)?.files?.filter(row=>row.pass!==undefined)??[],sum=(key:"pass"|"fail"|"skip"):number=>rows.reduce((total,row)=>total+(row[key]??0),0);
 return rows.length?Object.freeze({passed:sum("pass"),failed:sum("fail"),skipped:sum("skip")}):undefined;
}
/** 🔢️ The sum of counts, `undefined` when none is known. */
export function landSumCountsV1(counts:readonly (LandTestCountsV1|undefined)[]):LandTestCountsV1|undefined{
 const known=counts.filter((row):row is LandTestCountsV1=>row!==undefined);
 return known.length?Object.freeze({passed:known.reduce((sum,row)=>sum+row.passed,0),failed:known.reduce((sum,row)=>sum+row.failed,0),skipped:known.reduce((sum,row)=>sum+row.skipped,0)}):undefined;
}
/** 🕳️ Whether counted cases show nothing: none passed and none failed, as when every test of the file is skipped on this machine. */
export const landNothingShownV1=(counts:LandTestCountsV1|undefined):boolean=>counts!==undefined&&counts.passed===0&&counts.failed===0;
/** 📍️ Whether the row of `answered` is about the asked file: the same path, or the feature of the case folder the asked adapter lies in, under which a run names every adapter of that case. */
export const landRowAnswersV1=(asked:string,answered:string):boolean=>answered===asked||answered.endsWith(".feature")&&dirname(answered)===dirname(asked)&&basename(dirname(dirname(asked)))==="🧪️tests";

/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet, or whose failing run says a pinned test tool is not provisioned on its host, is not verified (listed with what is missing, neither passed nor failed); a file that was not run for lack of capacity is expired (its wait line is the holder), also neither passed nor failed; a file whose test program ended without any test result (`notRun` `fault`) is not verified as well, and keeps its gate from reading as passed; every other file that did not pass names its failing tests, its status and the tail of its output.; with `asked`, every file no row answers is left not verified. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1(),asked:readonly string[]=[]):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[];expired:readonly LandExpiredV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];
 for(const file of asked)if(!(result as {files:readonly {file:string}[]}).files.some(row=>landRowAnswersV1(file,row.file)))notVerified.push({file,missing:"no test ran for it / kein Test lief dafür",fault:true});
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[];notRun?:string}[]}).files)if(row.unverified!==undefined)notVerified.push({file:row.file,missing:row.error??""});
 else if(row.notRun==="capacity")expired.push({file:row.file,holder:row.error??""});
 else if(row.notRun==="banned"){lines.push(row.error??row.file);notVerified.push({file:row.file,missing:row.error??"",banned:true});}
 else if(row.notRun==="fault")notVerified.push({file:row.file,missing:row.error??"",fault:true});
 else if(row.status!=="passed"){
  const output=(row.error??"")+"\n"+(row.tail??""),detail=row.status+" "+output.split("\n").filter(Boolean).slice(-6).join(" | "),tool=missingPinnedToolV1(output);
  if(tool!==undefined){notVerified.push({file:row.file,missing:"tool "+tool});continue;}
  lines.push(row.file+": "+detail);
  failures.push({file:row.file,names:landFailedTestNamesV1(output),timedOut:landTimedOutTestNamesV1(output),detail,bound:limits.gates.workspaceBound.some(marker=>output.includes(marker))});
 }
 return {lines,failures,notVerified,expired};
}

/** ⏱️ The names of the failing tests of a runner output that failed by their per-test timeout: a `(fail) <name>` line followed by `this test timed out after <n>ms`, each name once, sorted. */
export function landTimedOutTestNamesV1(output:string):readonly string[]{
 const found=new Set<string>();let current:string|undefined;
 for(const line of output.split("\n")){
  const failed=/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/u.exec(line);
  if(failed!==null)current=failed[1]!.trim();
  else if(current!==undefined&&/^\s*\^ this test timed out after \d+ms/u.test(line)){found.add(current);current=undefined;}
 }
 return Object.freeze([...found].sort());
}
