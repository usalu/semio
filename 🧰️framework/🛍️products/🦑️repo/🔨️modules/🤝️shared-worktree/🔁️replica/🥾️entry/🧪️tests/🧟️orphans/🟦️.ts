/** 🧟️ A test run leaves no process behind: the sandbox processes are selected by the shared vectors and the Python oracle, and the guard of a runner ends them even when the runner itself is killed. */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {processRowsV1,sandboxProcessesV1} from "./🪓️reap.mjs";
import fixture from "./🔣️.json" with {type:"json"};

test("every vector selects the processes of the fixture and of the oracle",()=>{
 const oracle=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.expected));
 for(const row of fixture.cases)expect({name:row.name,found:sandboxProcessesV1(row.rows,row.roots,(row as {self?:number}).self)}).toEqual({name:row.name,found:row.expected});
});

test("a runner that is killed leaves no process of its sandbox",async()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"entry-orphans-"))),sleeper=join(scratch,"sleeper.mjs"),runner=join(scratch,"runner.ts"),below=()=>sandboxProcessesV1(processRowsV1(),[scratch],process.pid);
 writeFileSync(sleeper,"setInterval(()=>{},1000);\n");
 writeFileSync(runner,`import {spawn} from "node:child_process";\nimport {guardSandboxV1} from ${JSON.stringify(join(import.meta.dir,"..","🧰️support.ts"))};\nguardSandboxV1(${JSON.stringify(scratch)});\nspawn(process.execPath,[${JSON.stringify(sleeper)}],{stdio:"ignore",detached:true}).unref();\nsetInterval(()=>{},1000);\n`);
 const child=spawn(process.execPath,[runner],{stdio:"ignore"}),until=async(done:()=>boolean)=>{const end=Date.now()+20_000;while(!done()){if(Date.now()>end)throw Error("timed out");await Bun.sleep(100);}};
 try{
  await until(()=>below().length>=2);
  child.kill("SIGKILL");
  await until(()=>below().length===0);
  expect(below()).toEqual([]);
 }finally{child.kill("SIGKILL");for(const pid of below())try{process.kill(pid,"SIGKILL");}catch{}rmSync(scratch,{recursive:true,force:true});}
},60_000);
