/** 🗜️ Contract: the output of a run that ended over an hour ago is packed so that every gzip tool reads the same bytes, its times stay, the listing of the runs shows it as before; a running, a fresh and a short run stay as they are, a cancelled pass leaves no half file. The oracle that reads the packed bytes is Python's gzip.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {listRunsV1,runIdV1,runsDirectoryV1} from "../../🟦️.ts";
import {packEndedRunsV1,packRunOutputV1,runPackDueV1,runPackLineV1,RUN_PACK_POLICY_V1} from "../🟦️.ts";
import table from "./🔣️.json" with {type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"run-pack-"));roots.push(root);return root;},now=Date.now(),minute=60000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const text=(bytes:number)=>"[repo] still working after 10 s; last phase started: source.served\n".repeat(Math.ceil(bytes/60)).slice(0,bytes);
const make=(root:string,index:number,row:Readonly<{state:string;endedMinutes:number|null;writtenMinutes:number;bytes:number}>)=>{
 const id=runIdV1(now-2000*minute+index*1000,process.pid,"pack0"+index),folder=join(runsDirectoryV1(root),id),output=join(folder,"output.log"),at=new Date(now-row.writtenMinutes*minute);
 mkdirSync(folder,{recursive:true});writeFileSync(output,text(row.bytes),{mode:0o600});
 writeFileSync(join(folder,"run.json"),JSON.stringify({version:1,id,command:"repo test",pid:process.pid,startedAtMs:now-2000*minute,state:row.state,...row.endedMinutes===null?{}:{finishedAtMs:now-row.endedMinutes*minute,exitCode:row.state==="finished"?0:1}}));
 for(const path of[output,join(folder,"run.json"),folder])utimesSync(path,at,at);
 return{id,folder,output,packed:join(folder,RUN_PACK_POLICY_V1.packedFile),at};
};

test("the rule: ended an hour ago, untouched since, worth a block",()=>{
 for(const row of table.cases)expect(runPackDueV1({record:{state:row.state as never,...row.endedMinutes===null?{}:{finishedAtMs:now-row.endedMinutes*minute}},output:{bytes:row.bytes,writtenMs:now-row.writtenMinutes*minute},now}),row.name).toBe(row.packs);
 expect(runPackDueV1({record:null,output:{bytes:99999,writtenMs:0},now})).toBe(false);
});

test("a pass packs exactly the runs the rule names; python reads the same bytes, the times stay and the listing is the same",async()=>{
 const root=fresh(),runs=table.cases.map((row,index)=>({row,...make(root,index,row)})),listed=()=>listRunsV1(root,{now:()=>now,birth:()=>"unknown" as never}).map(record=>[record.id,record.state]),before=listed(),planned=await packEndedRunsV1({directory:runsDirectoryV1(root),dryRun:true,now:()=>now});
 expect(planned.runs).toBe(2);for(const run of runs)expect(existsSync(run.output)).toBe(true);
 const receipt=await packEndedRunsV1({directory:runsDirectoryV1(root),now:()=>now});
 expect(receipt.runs).toBe(2);expect(receipt.afterBytes).toBeLessThan(receipt.beforeBytes/8);
 for(const run of runs){
  expect(existsSync(run.output),run.row.name).toBe(!run.row.packs);expect(existsSync(run.packed),run.row.name).toBe(run.row.packs);
  expect(statSync(run.folder).mtimeMs).toBe(run.at.getTime());
  if(!run.row.packs)continue;
  expect(statSync(run.packed).mtimeMs).toBe(run.at.getTime());if(process.platform!=="win32")expect(statSync(run.packed).mode&0o777).toBe(0o600);
  const read=spawnSync("python3",["-I","-c","import gzip,sys;sys.stdout.buffer.write(gzip.open(sys.argv[1]).read())",run.packed],{encoding:"utf8",maxBuffer:1<<24});
  expect(read.status,read.stderr).toBe(0);expect(read.stdout).toBe(text(run.row.bytes));
 }
 expect(listed()).toEqual(before);
 expect((await packEndedRunsV1({directory:runsDirectoryV1(root),now:()=>now})).runs,"a second pass finds nothing").toBe(0);
 for(const language of["en","de"]as const){expect(runPackLineV1(receipt,language)).toContain("2");expect(runPackLineV1(receipt,language)).not.toMatch(/\{[a-z]+\}/u);}
 expect(runPackLineV1({runs:0,beforeBytes:0,afterBytes:0},"en")).toBeUndefined();
});

test("what a late writer adds beside a packed output joins it, and a cancelled pass leaves the output and no half file",async()=>{
 const root=fresh(),run=make(root,1,table.cases[0]!);
 await packRunOutputV1(run.folder,now);appendFileSync(run.output,"late\n".repeat(5000));utimesSync(run.output,run.at,run.at);
 expect(await packRunOutputV1(run.folder,now)).toBeDefined();expect(existsSync(run.output)).toBe(false);
 const read=spawnSync("python3",["-I","-c","import gzip,sys;sys.stdout.buffer.write(gzip.open(sys.argv[1]).read())",run.packed],{encoding:"utf8",maxBuffer:1<<24});
 expect(read.stdout).toBe(text(table.cases[0]!.bytes)+"late\n".repeat(5000));
 const other=make(root,2,{...table.cases[0]!,bytes:4000000}),stop=AbortSignal.abort(new Error("stop"));
 await expect(packEndedRunsV1({directory:runsDirectoryV1(root),now:()=>now,signal:stop})).rejects.toThrow("stop");
 await expect(packRunOutputV1(other.folder,now,stop)).rejects.toThrow();
 expect(readFileSync(other.output,"utf8").length).toBe(4000000);expect(readdirSync(other.folder).sort()).toEqual(["output.log","run.json"]);
});

test("a pass that ended after the packed file took its place and before the output went leaves no doubled text",async()=>{
 const root=fresh(),run=make(root,1,table.cases[0]!),whole=readFileSync(run.output);
 await packRunOutputV1(run.folder,now);const packed=readFileSync(run.packed);
 writeFileSync(run.output,whole);for(const path of[run.output,run.folder])utimesSync(path,run.at,run.at);
 expect(await packRunOutputV1(run.folder,now)).toEqual({beforeBytes:whole.length+packed.length,afterBytes:packed.length});
 expect(existsSync(run.output)).toBe(false);expect(readFileSync(run.packed).equals(packed)).toBe(true);expect(statSync(run.folder).mtimeMs).toBe(run.at.getTime());
});
