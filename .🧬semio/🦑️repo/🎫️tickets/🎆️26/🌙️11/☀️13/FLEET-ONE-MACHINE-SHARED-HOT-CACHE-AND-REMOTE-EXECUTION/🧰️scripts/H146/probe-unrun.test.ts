/** 🔎️ H146: what `repo test-file --json` prints and does on a worker for the files whose verdict was never JSON. */
import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
const files=readFileSync(import.meta.dir+"/payload/unrun.txt","utf8").split("\n").filter(Boolean);
test("H146 probe unrun",()=>{
 for(const file of files){
  const t0=Date.now(),r=spawnSync("/Users/ueli/.local/bin/repo",["test-file","--json","--lang","en","--",file],{cwd:process.cwd(),env:{...process.env,SEMIO_TEST_FILE_OFFLOAD:"never"},maxBuffer:1<<28,timeout:600000});
  const out=r.stdout?.toString("utf8")??"",err=r.stderr?.toString("utf8")??"";let parsed="no";try{JSON.parse(out);parsed="yes";}catch(e){parsed=String((e as Error).message).slice(0,80);}
  console.log("H146ROW "+JSON.stringify({file:file.slice(-110),seconds:(Date.now()-t0)/1000,status:r.status,signal:r.signal,stdoutBytes:out.length,stderrBytes:err.length,json:parsed,stdoutHead:out.slice(0,200),stdoutTail:out.slice(-500),stderrTail:err.slice(-500)}));
 }
 expect(true).toBe(true);
},3000000);
