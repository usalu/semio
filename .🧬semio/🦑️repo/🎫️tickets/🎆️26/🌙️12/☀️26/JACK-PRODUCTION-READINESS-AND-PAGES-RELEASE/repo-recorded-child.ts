import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { releaseRunId } from "./release-run-cut";

type RepoRun = Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
const terminalRun=(line:string)=>/^Run (\S+) ended with exit code (\d+):/u.exec(line);

/** 🪪 Requires the complete successful record for a specifically launched Repo command. */
export async function readCompletedRepoRunV1(root:string,id:string,args:readonly string[]){
 assert.match(id,releaseRunId);
 const cwd=join(root,".cache","f","runs",id);
 const record:RepoRun=JSON.parse(await readFile(join(cwd,"run.json"),"utf8"));
 assert.equal(record.id,id);
 const expected=new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
 assert.equal(record.command,expected);
 assert.equal(record.state,"finished");
 assert.equal(record.exitCode,0);
 assert(Number.isSafeInteger(record.startedAtMs)&&Number.isSafeInteger(record.finishedAtMs)&&record.finishedAtMs>=record.startedAtMs);
 return {record,log:await readFile(join(cwd,"output.log"),"utf8")};
}

/** 📡 Runs one Repo child with live output and retains its real terminal Repo identity. */
export async function runRecordedRepoV1(root:string,args:readonly string[],signal:AbortSignal,overrides:NodeJS.ProcessEnv={}){
 signal.throwIfAborted();
 const env={...process.env,...overrides};
 delete env.SEMIO_RUN_ID;
 delete env.SEMIO_RUN_DIRECTORY;
 const child=Bun.spawn(["repo",...args],{cwd:root,env,stdin:"ignore",stdout:"pipe",stderr:"pipe",signal});
 const starts=new Set<string>(),ends=new Map<string,number>();
 const observe=async(stream:ReadableStream<Uint8Array>,out:NodeJS.WriteStream)=>{
  const decoder=new TextDecoder();
  let head="";
  function line(text:string){
   const start=/^Run (\S+): output and log are kept on this machine in /u.exec(text);
   if(start&&releaseRunId.test(start[1]!))starts.add(start[1]!);
   const end=terminalRun(text);
   if(end&&releaseRunId.test(end[1]!))ends.set(end[1]!,Number(end[2]));
  }
  for await(const bytes of stream){
   if(!out.write(bytes))await once(out,"drain",{signal});
   const part=decoder.decode(bytes,{stream:true});
   const lines=part.split("\n");
   for(const chunk of lines.slice(0,-1)){line((head+chunk).slice(0,512));head="";}
   head=(head+lines.at(-1)).slice(0,512);
  }
  line(head+decoder.decode());
 };
 let status:number;
 try{[status]=await Promise.all([child.exited,observe(child.stdout,process.stdout),observe(child.stderr,process.stderr)]);}
 catch(error){child.kill("SIGINT");await child.exited;throw error;}
 signal.throwIfAborted();
 assert.equal(status,0,"Repo command failed: "+args[0]);
 const completed=[];
 for(const id of starts){
  if(ends.get(id)!==0)continue;
  const row=JSON.parse(await readFile(join(root,".cache","f","runs",id,"run.json"),"utf8"));
  if(row.id===id&&row.pid===child.pid)completed.push(id);
 }
 assert.equal(completed.length,1,"Expected one successful Repo run for the launched child");
 return readCompletedRepoRunV1(root,completed[0]!,args);
}
