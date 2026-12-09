import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import policySchema from "../../🧬️schema/🔣️.json";
import {requestReplacementV1,supervisionOfV1,superviseWorkersV1} from "../🟨️.mjs";

const policy=policySchema.$defs.Policy.const,here=import.meta.dir,bases:string[]=[];
const scratch=():string=>{const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-supervision-")));bases.push(base);return base;};
afterAll(()=>{for(const base of bases)rmSync(base,{recursive:true,force:true});});

test("a trampoline that supervises its workers replaces a worker that asks for a restart in process, on the command line and environment of its request, without the pin of the door that asked",async()=>{
 const base=scratch(),seen:{argv:readonly string[];environment:Record<string,string|undefined>}[]=[];
 const code=await superviseWorkersV1({argv:["repo","run","repo-mcp:install"],environment:{SEMIO_SEALED_PARTITION_PIN:"pin",SEMIO_KEEP:"kept"},channelRoot:base,run:async(argv,environment)=>{
  seen.push({argv,environment});
  if(seen.length===3)return 0;
  const supervision=supervisionOfV1(environment,process.pid);expect(supervision).toBeDefined();
  requestReplacementV1(supervision!,["bun","script.ts",...argv],{SEMIO_STALE_REEXEC:String(seen.length),SEMIO_SEALED_DOOR_DIGEST:"door",NOT_SEMIO:"dropped"});
  return 75;
 }});
 expect(code).toBe(0);
 expect(seen.map(row=>row.argv)).toEqual([["repo","run","repo-mcp:install"],["repo","run","repo-mcp:install"],["repo","run","repo-mcp:install"]]);
 expect(seen[0]!.environment.SEMIO_SEALED_PARTITION_PIN,"the first start keeps what its caller passed").toBe("pin");
 expect(seen.slice(1).map(row=>row.environment.SEMIO_SEALED_PARTITION_PIN),"a replacement never takes the pin of the door that asked").toEqual([undefined,undefined]);
 expect(seen.slice(1).map(row=>row.environment.SEMIO_STALE_REEXEC)).toEqual(["1","2"]);
 expect(seen.every(row=>row.environment.SEMIO_KEEP==="kept"&&row.environment.NOT_SEMIO===undefined)).toBe(true);
 expect(readdirSync(base).filter(name=>name.startsWith(policy.channelPrefix)),"the channel is removed").toEqual([]);
});

test("a worker that ends with the restart code without a request, or with any other code, ends the command with that code",async()=>{
 const base=scratch();
 expect(await superviseWorkersV1({argv:["repo","x"],environment:{},channelRoot:base,run:async()=>75})).toBe(75);
 expect(await superviseWorkersV1({argv:["repo","x"],environment:{},channelRoot:base,run:async()=>3})).toBe(3);
 expect(await superviseWorkersV1({argv:["repo","x"],environment:{},channelRoot:base,run:async()=>undefined})).toBeUndefined();
});

const chain=(mode:"supervised"|"plain")=>{
 const base=scratch(),log=join(base,"log.jsonl"),trampoline=join(base,"trampoline.mjs"),worker=join(base,"worker.mjs");
 const supervision=pathToFileURL(join(here,"..","🟨️.mjs")).href,reexec=pathToFileURL(join(here,"..","..","🟨️.mjs")).href,stamps=pathToFileURL(join(here,"..","..","..","🟨️.mjs")).href;
 writeFileSync(worker,`import{appendFileSync}from"node:fs";
import{runWithStaleReexecV1}from${JSON.stringify(reexec)};
import{StaleImplementationErrorV1}from${JSON.stringify(stamps)};
const attempt=Number(process.env.SEMIO_STALE_REEXEC??"0");
appendFileSync(process.env.FIXTURE_LOG,JSON.stringify({role:"worker",pid:process.pid,ppid:process.ppid,attempt})+"\\n");
process.argv=[process.execPath,${JSON.stringify(trampoline)},...process.argv.slice(2)];
const outcome=await runWithStaleReexecV1(async()=>{if(attempt<3)throw new StaleImplementationErrorV1([{id:"x.y",own:"1",live:"2"}],{languages:["en"]});},{outermost:true,sleep:async()=>{}});
process.exitCode=outcome.status==="completed"?7:outcome.code;
`);
 writeFileSync(trampoline,`import{spawn}from"node:child_process";
import{appendFileSync}from"node:fs";
import{superviseWorkersV1}from${JSON.stringify(supervision)};
appendFileSync(process.env.FIXTURE_LOG,JSON.stringify({role:"trampoline",pid:process.pid,ppid:process.ppid})+"\\n");
const start=(argv,environment)=>new Promise(accept=>spawn(process.execPath,[${JSON.stringify(worker)},...argv],{stdio:"inherit",env:environment}).once("close",code=>accept(code)));
process.exitCode=${mode==="supervised"?"await superviseWorkersV1({argv:process.argv.slice(2),environment:process.env,run:start})":"await start(process.argv.slice(2),process.env)"};
`);
 const env={...process.env,FIXTURE_LOG:log,SEMIO_LANGUAGE:"en"} as Record<string,string|undefined>;
 for(const key of Object.keys(env))if(key.startsWith("SEMIO_STALE_REEXEC")||key==="SEMIO_SCRIPT_PROCESS_INVOCATION")delete env[key];
 const run=Bun.spawnSync([process.execPath,trampoline,"repo","run","repo-mcp:install"],{env:env as Record<string,string>,stderr:"pipe",stdout:"pipe"});
 const rows=readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line)) as {role:string;pid:number;ppid:number;attempt?:number}[];
 return{run,rows,workers:rows.filter(row=>row.role==="worker"),trampolines:rows.filter(row=>row.role==="trampoline")};
};

test("behind a trampoline the restart chain stays one trampoline and one worker at a time, every worker its direct child, and ends with the command's code",()=>{
 const{run,workers,trampolines,rows}=chain("supervised");
 expect(run.exitCode,run.stderr.toString()).toBe(7);
 expect(workers.map(row=>row.attempt)).toEqual([0,1,2,3]);
 expect(trampolines.length,"no door below the door").toBe(1);
 expect(rows.length).toBe(5);
 expect(workers.every(row=>row.ppid===trampolines[0]!.pid),"every worker is a direct child of the one trampoline").toBe(true);
});

test("without the supervision of the trampoline the same restarts nest one trampoline and one worker per attempt (the observed incident)",()=>{
 const{run,workers,trampolines}=chain("plain");
 expect(run.exitCode,run.stderr.toString()).toBe(7);
 expect(trampolines.length).toBe(4);
 expect(new Set(workers.map(row=>row.ppid)).size,"each worker waits below another trampoline").toBe(4);
});
