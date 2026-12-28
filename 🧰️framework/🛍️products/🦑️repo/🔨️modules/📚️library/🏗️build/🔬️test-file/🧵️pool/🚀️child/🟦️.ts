import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,existsSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {validateTestFileDocumentV1,type TestFilePolicyV1,type TestFileResultV1} from "../../🟦️.ts";
import {testFileRunningTestV1,type TestFilePoolJobV1,type TestFilePoolPortsV1,type TestFilePoolVerdictV1} from "../🟦️.ts";

/** 🎛️ What the child runs of a pool are made of: the program that runs `test-file` for one file, the working directory, the environment they inherit, the policy and the arguments of one child call (tests replace the arguments with a fixture program). */
export type TestFileChildInputV1=Readonly<{program:string;cwd:string;environment:NodeJS.ProcessEnv;rules:TestFilePolicyV1;language:string;level?:string;arguments?:(file:string)=>readonly string[];scratch?:string}>;

/** 🚀️ The ports of a pool whose runs are child processes of `repo test-file --json -- <file>`: each child is its own process group, reports its verdict through the result channel and the running test through the progress file that the test preload keeps, gets `jobs=1` so it never fans out again, and has its whole process tree ended gracefully when the signal of its run aborts. `dispose` removes the scratch directory. */
export function createTestFileChildRunnerV1(input:TestFileChildInputV1):Readonly<{ports:Pick<TestFilePoolPortsV1,"run"|"admitted"|"currentTest"|"partialOutput">;dispose:()=>void}>{
 const variables=input.rules.pool.variables,keep=input.rules.limits.tailCharacters*4,directory=input.scratch??mkdtempSync(join(tmpdir(),"semio-test-file-")),outputs=new Map<number,string>();
 mkdirSync(directory,{recursive:true});
 const progress=(job:TestFilePoolJobV1)=>join(directory,job.index+".progress"),result=(job:TestFilePoolJobV1)=>join(directory,job.index+".json");
 const run=(job:TestFilePoolJobV1,signal:AbortSignal):Promise<TestFilePoolVerdictV1>=>new Promise((resolve,reject)=>{
  const args=input.arguments?.(job.file)??["test-file","--json","--language",input.language,...input.level===undefined?[]:["--level",input.level],"--",job.file];
  const child=spawn(input.program,[...args],{cwd:input.cwd,env:{...input.environment,[input.rules.result.variable]:result(job),[variables.progress]:progress(job),[variables.jobs]:"1"},detached:process.platform!=="win32",stdio:["ignore","pipe","pipe"],windowsHide:true});
  outputs.set(job.index,"");
  const take=(chunk:Buffer)=>{const text=(outputs.get(job.index)??"")+chunk.toString("utf8");outputs.set(job.index,text.length>keep*2?text.slice(text.length-keep):text);};
  child.stdout.on("data",take);child.stderr.on("data",take);
  const end=()=>{void terminateOwnedChildTreeGracefullyV1(child).catch(()=>undefined);};
  if(signal.aborted)end();else signal.addEventListener("abort",end,{once:true});
  child.once("error",error=>{signal.removeEventListener("abort",end);reject(error);});
  child.once("close",(exit,killed)=>{
   signal.removeEventListener("abort",end);
   if(signal.aborted){reject(signal.reason instanceof Error?signal.reason:Error("aborted"));return;}
   let rows:TestFileResultV1["files"]=[];
   try{const document=JSON.parse(readFileSync(result(job),"utf8")) as TestFileResultV1;if(validateTestFileDocumentV1("Result",document).length===0)rows=document.files;}catch{rows=[];}
   resolve({rows,output:outputs.get(job.index)??"",exit,signal:killed});
  });
 });
 return {
  ports:{
   run,
   admitted:job=>existsSync(progress(job)),
   currentTest:job=>testFileRunningTestV1(progress(job)),
   partialOutput:job=>outputs.get(job.index)??"",
  },
  dispose:()=>{rmSync(directory,{recursive:true,force:true});},
 };
}
