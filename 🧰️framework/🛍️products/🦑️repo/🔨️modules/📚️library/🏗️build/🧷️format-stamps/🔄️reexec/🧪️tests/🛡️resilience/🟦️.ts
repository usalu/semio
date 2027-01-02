import {afterAll,expect,test} from "bun:test";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import policySchema from "../../🧬️schema/🔣️.json";
import stampSchema from "../../../🧬️schema/🔣️.json";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createFormatStampsV1,StaleImplementationErrorV1,formatStampProtocolV1,staleImplementationOfV1} from "../../../🟨️.mjs";
import {partitionDigestVariableV1,partitionRootVariableV1} from "../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {concurrentEditV1,staleImplementationV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {runSealedPhaseV1,sealedPhaseV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🟦️.ts";
import {registerRestartResumptionV1,resumedArgumentsV1,runWithStaleReexecV1,settleHalfEditedLoadV1,superviseReplacementsV1} from "../../🟨️.mjs";
import {replacementEnvironmentV1,supervisionOfV1,takeReplacementRequestV1} from "../../🤝️supervision/🟨️.mjs";
import {implementationPinnedV1} from "../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {sourceCutResumeArgumentsV1} from "../../../../../🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts";
import {runRootCommandWithRestartV1} from "../../../../../🚨️policy/🧭️entrypoints/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),scratches:string[]=[],protocol=formatStampProtocolV1(),policy=policySchema.$defs.Policy.const;
const scratch=()=>{const path=mkdtempSync(join(realpathSync(tmpdir()),"rx-"));scratches.push(path);return path;};
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const stale=()=>new StaleImplementationErrorV1([{id:"x.y",own:"1",live:"2"}],{languages:["en"]});
const half=(path:string)=>Object.assign(new Error("Cannot find module './gone' from '"+path+"'"),{name:"ResolveMessage",referrer:path});

test("the fixture is closed under its schema, and the cut resumption agrees with an independent Python implementation",()=>{
 const ajv=new Ajv({strict:false}),valid=ajv.compile({$defs:policySchema.$defs,$ref:"#/$defs/ResumptionCase"}),python=testPythonV1();
 expect(python).toBeTruthy();
 const oracle=`import json,sys
rows=json.load(sys.stdin)
def resume(argv,digest):
    last=argv[-1] if argv else None
    if last=="--source-cut": named="--source-cut="+digest
    elif last=="--source-cut=gis": named="--source-cut=gis@"+digest
    else: return argv
    return argv[:-1]+[named]
print(json.dumps([resume(r["argv"],r["digest"]) for r in rows]))`;
 const answer=JSON.parse(Bun.spawnSync([python!,"-I","-c",oracle],{stdin:new TextEncoder().encode(JSON.stringify(fixture.resumption))}).stdout.toString());
 fixture.resumption.forEach((row,index)=>{
  expect(valid(row),row.name).toBe(true);
  expect(answer[index],row.name).toEqual(row.expected);
  expect(sourceCutResumeArgumentsV1(row.argv,row.digest)??row.argv,row.name).toEqual(row.expected);
 });
});

test("a half-edited module that settles restarts for free, and the decision follows the declared table",async()=>{
 for(const row of fixture.settle){
  const sleeps:number[]=[],quiet=[...row.quiet];let clock=0;
  const free=await settleHalfEditedLoadV1({origin:"load",...row.path===null?{}:{path:row.path}},{sleep:async(ms:number)=>{sleeps.push(ms);clock+=ms;},quiet:()=>quiet.length>1?quiet.shift()!:quiet[0]!,age:()=>row.ageMilliseconds??undefined,now:()=>clock,freeRestarts:row.freeRestarts});
  expect(free,row.name).toBe(row.free);expect(sleeps,row.name).toEqual(row.sleeps);
 }
 let clock=0;
 expect(await settleHalfEditedLoadV1({origin:"load",path:"/a/b.ts"},{sleep:async(ms:number)=>{clock+=ms;},quiet:()=>500,age:()=>10,now:()=>clock}),"an edit that never settles is a real failure after the patience").toBe(false);
 expect(clock).toBeGreaterThanOrEqual(policy.settle.patienceMilliseconds);
 expect(await settleHalfEditedLoadV1({origin:"exit",path:"/a/b.ts"},{quiet:()=>0,age:()=>1}),"only load failures settle").toBe(false);
});

test("the load failure names the module, and a settled load failure does not use up the bounded restart budget",async()=>{
 expect(staleImplementationOfV1(half("/work/a.ts"))).toMatchObject({origin:"load",path:"/work/a.ts"});
 expect(staleImplementationOfV1(Object.assign(new Error("Export named 'x' not found"),{name:"BuildMessage",position:{file:"/work/b.ts",line:3}}))).toMatchObject({origin:"load",path:"/work/b.ts"});
 expect(staleImplementationOfV1(Object.assign(new Error("Cannot find module 'rel'"),{name:"ResolveMessage",referrer:"relative.ts"}))?.path).toBeUndefined();
 const calls:{environment:Record<string,string|undefined>}[]=[],pauses:number[]=[],written:string[]=[];
 const options={environment:{SEMIO_LANGUAGE:"en"} as Record<string,string|undefined>,argv:["bun","/repo/script.ts","dev"],execPath:"bun",execArgv:[],launch:async(row:{environment:Record<string,string|undefined>})=>{calls.push(row);return 0;},write:(text:string)=>{written.push(text);},sleep:async(ms:number)=>{pauses.push(ms);},outermost:true,ranMilliseconds:1000};
 expect(await runWithStaleReexecV1(async()=>{throw half("/work/a.ts");},{...options,settle:async()=>true,parentPid:0})).toEqual({status:"reexecuted",code:0});
 expect(calls[0]!.environment.SEMIO_STALE_REEXEC).toBe("0");expect(calls[0]!.environment[policy.settle.environment]).toBe("1");expect(pauses).toEqual([]);expect(written.join("")).toContain("without using up a restart");
 expect(await runWithStaleReexecV1(async()=>{throw half("/work/a.ts");},{...options,environment:{...options.environment,SEMIO_STALE_REEXEC:String(protocol.maximumReexecutions)},settle:async()=>true,parentPid:0})).toEqual({status:"reexecuted",code:0});
 expect(await runWithStaleReexecV1(async()=>{throw half("/work/a.ts");},{...options,settle:async()=>false,parentPid:0})).toEqual({status:"reexecuted",code:0});
 expect(calls[2]!.environment.SEMIO_STALE_REEXEC).toBe("1");expect(calls[2]!.environment[policy.settle.environment]).toBe("0");expect(pauses).toEqual([protocol.loadFailure.backoffMs[0]]);
 expect(await runWithStaleReexecV1(async()=>{throw half("/work/a.ts");},{...options,environment:{...options.environment,SEMIO_STALE_REEXEC:String(protocol.maximumReexecutions)},settle:async()=>false,parentPid:0})).toEqual({status:"exhausted",code:75});
});

test("a peer edit of a loaded implementation never restarts a pinned root command and the captured cut stays the one",async()=>{
 const base=scratch(),file=join(base,"s.json"),table={...protocol,stamps:[{id:"p.format",schema:"s.json",pointer:"/f/stamp"}],resources:[]};
 writeFileSync(file,JSON.stringify({f:{stamp:"A"}}));
 const registry=createFormatStampsV1({base,table:table as never,environment:{}});registry.declare("p.format",{f:{stamp:"A"}});
 const peerEdit=()=>writeFileSync(file,JSON.stringify({f:{stamp:"B"}}));
 let captures=0;const digests:string[]=[],launches:unknown[]=[];
 const command=async()=>{captures++;digests.push(fixture.chain.digest);expect(implementationPinnedV1()).toBe(true);peerEdit();registry.ensureCurrent();digests.push(fixture.chain.digest);};
 const outcome=await runRootCommandWithRestartV1(command,{environment:{SEMIO_LANGUAGE:"en"},launch:async(row)=>{launches.push(row);return 0;}});
 expect(outcome).toEqual({status:"completed"});expect(launches).toEqual([]);expect(captures).toBe(1);expect(new Set(digests).size).toBe(1);
 expect(implementationPinnedV1()).toBe(false);
 writeFileSync(file,JSON.stringify({f:{stamp:"A"}}));
 const unpinned=await runWithStaleReexecV1(async()=>{peerEdit();registry.ensureCurrent();},{environment:{SEMIO_LANGUAGE:"en"},outermost:true,argv:["bun","/repo/script.ts"],execArgv:[],execPath:"bun",launch:async()=>0,write:()=>{},parentPid:0});
 expect(unpinned.status,"an unpinned command still yields, which is what the pin prevents").toBe("reexecuted");
});

test("replacements are supervised one at a time on the captured cut, in process",async()=>{
 const {causes,digest,maximumWorkers,launches}=fixture.chain,withdraw=registerRestartResumptionV1("chain-test",argv=>argv.at(-1)==="--source-cut"?[...argv.slice(0,-1),"--source-cut="+digest]:undefined,()=>{});
 const base=scratch(),seen:{args:readonly string[];environment:Record<string,string|undefined>}[]=[];let active=0,peak=0;
 const failure=(cause:string)=>cause==="load"?half("/work/a.ts"):stale();
 const launch=async(row:{execPath:string;args:readonly string[];environment:Record<string,string|undefined>;started?:(pid:number)=>void}):Promise<number>=>{
  active++;peak=Math.max(peak,active);seen.push({args:row.args,environment:row.environment});row.started?.(process.pid);
  try{
   const index=seen.length-1,cause=causes[index];
   const outcome=await runWithStaleReexecV1(async()=>{if(cause!==undefined)throw failure(cause);},{environment:row.environment,outermost:true,argv:["bun",...row.args],execArgv:[],execPath:"bun",launch,write:()=>{},sleep:async()=>{},settle:async()=>true,parentPid:process.pid,ranMilliseconds:1000});
   return outcome.status==="completed"?0:outcome.code;
  }finally{active--;}
 };
 try{
  const first=await runWithStaleReexecV1(async()=>{throw stale();},{environment:{SEMIO_LANGUAGE:"en"},outermost:true,argv:["bun","/repo/script.ts","dev","playground","sourcing","react","prototype","--source-cut"],execArgv:[],execPath:"bun",launch,write:()=>{},sleep:async()=>{},parentPid:0});
  expect(first).toEqual({status:"reexecuted",code:0});
 }finally{withdraw();}
 expect(seen.length).toBe(launches);expect(peak).toBe(maximumWorkers);
 for(const row of seen)expect(row.args.at(-1)).toBe("--source-cut="+digest);
 expect(seen.every(row=>row.environment[policy.supervisorEnvironment]?.startsWith(process.pid+"."))).toBe(true);
 expect(readdirSync(tmpdir()).filter(name=>name.startsWith(policy.channelPrefix+process.pid+"-")),"no channel file is left behind").toEqual([]);
 expect(base).toBeTruthy();
});

test("a replacement never inherits the sealed door pin of the worker that asked for it, so its door can promote the current implementation instead of repeating the restart",async()=>{
 const ajv=new Ajv({strict:false}),valid=ajv.compile({$defs:policySchema.$defs,$ref:"#/$defs/ReplacementEnvironmentCase"}),python=testPythonV1();
 expect(python).toBeTruthy();
 const oracle=`import json,sys
rows=json.load(sys.stdin)
names=set(rows["names"])
print(json.dumps([{k:v for k,v in r["environment"].items() if k not in names} for r in rows["rows"]]))`;
 const answer=JSON.parse(Bun.spawnSync([python!,"-I","-c",oracle],{stdin:new TextEncoder().encode(JSON.stringify({names:policy.replacementUnset,rows:fixture.replacementEnvironment}))}).stdout.toString());
 expect([...policy.replacementUnset].sort(),"the declared names are the ones the sealed door sets").toEqual(["SEMIO_SEALED_DOOR_DIGEST","SEMIO_SEALED_PARTITION_OWNER","SEMIO_SEALED_PARTITION_PIN",partitionDigestVariableV1,partitionRootVariableV1].sort());
 fixture.replacementEnvironment.forEach((row,index)=>{
  expect(valid(row),row.name).toBe(true);
  expect(answer[index],row.name).toEqual(row.expected);
  expect(replacementEnvironmentV1(row.environment),row.name).toEqual(row.expected);
 });
 const seen:Record<string,string|undefined>[]=[],pinned=fixture.replacementEnvironment[0]!.environment;
 const outcome=await runWithStaleReexecV1(async()=>{throw stale();},{environment:{...pinned},outermost:true,argv:["bun","/repo/script.ts","run","x"],execArgv:[],execPath:"bun",launch:async(row:{environment:Record<string,string|undefined>})=>{seen.push(row.environment);return 0;},write:()=>{},sleep:async()=>{},parentPid:0});
 expect(outcome).toEqual({status:"reexecuted",code:0});
 expect(seen.length).toBe(1);
 for(const name of policy.replacementUnset)expect(seen[0]![name],name).toBeUndefined();
 expect(seen[0]!.SEMIO_LANGUAGE).toBe("en");expect(seen[0]!.PATH).toBe("/bin");expect(seen[0]!.SEMIO_STALE_REEXEC).toBe("1");
});

test("a forged, foreign or malformed replacement request is ignored",()=>{
 const base=scratch(),channel=join(base,"c.json"),nonce="a".repeat(32),good={version:1,nonce,pid:42,argv:["bun","script.ts"],environment:{SEMIO_X:"1"}};
 const take=(row:unknown,child:number|undefined=42)=>{writeFileSync(channel,typeof row==="string"?row:JSON.stringify(row));return takeReplacementRequestV1(channel,nonce,child);};
 expect(take(good)).toEqual({argv:["bun","script.ts"],environment:{SEMIO_X:"1"}});expect(existsSync(channel)).toBe(false);
 expect(take({...good,nonce:"b".repeat(32)})).toBeUndefined();
 expect(take(good,43),"another pid than the worker that was started").toBeUndefined();
 expect(take({...good,environment:{PATH:"/evil"}}),"only declared variables").toBeUndefined();
 expect(take({...good,argv:["bun"]})).toBeUndefined();
 expect(take("not json")).toBeUndefined();
 expect(takeReplacementRequestV1(join(base,"missing.json"),nonce,42)).toBeUndefined();
 const token=process.pid+"."+nonce;
 expect(supervisionOfV1({[policy.supervisorEnvironment]:token,[policy.channelEnvironment]:channel},process.pid)).toEqual({channel,nonce,pid:process.pid});
 expect(supervisionOfV1({[policy.supervisorEnvironment]:token,[policy.channelEnvironment]:channel},process.pid+1),"a grandchild is not supervised by the process it inherited the token from").toBeUndefined();
 expect(supervisionOfV1({},process.pid)).toBeUndefined();
});

test("across real processes the restart chain stays one supervisor and one worker, resumes on the same cut, and ends with the command's code",()=>{
 const base=scratch(),log=join(base,"log.jsonl"),script=join(base,"worker.mjs"),reexec=pathToFileURL(join(here,"..","..","🟨️.mjs")).href,stamps=pathToFileURL(join(here,"..","..","..","🟨️.mjs")).href;
 writeFileSync(script,`import{appendFileSync}from"node:fs";
import{runWithStaleReexecV1,registerRestartResumptionV1}from${JSON.stringify(reexec)};
import{StaleImplementationErrorV1}from${JSON.stringify(stamps)};
const attempt=Number(process.env.SEMIO_STALE_REEXEC??"0"),digest=${JSON.stringify(fixture.chain.digest)};
appendFileSync(process.env.FIXTURE_LOG,JSON.stringify({pid:process.pid,ppid:process.ppid,attempt,argv:process.argv.slice(2)})+"\\n");
registerRestartResumptionV1("fixture",argv=>argv.at(-1)==="--source-cut"?[...argv.slice(0,-1),"--source-cut="+digest]:undefined);
const outcome=await runWithStaleReexecV1(async()=>{if(attempt<4)throw new StaleImplementationErrorV1([{id:"x.y",own:"1",live:"2"}],{languages:["en"]});},{outermost:true,sleep:async()=>{}});
process.exitCode=outcome.status==="completed"?7:outcome.code;
`);
 const env={...process.env,FIXTURE_LOG:log,SEMIO_LANGUAGE:"en"} as Record<string,string|undefined>;
 for(const key of Object.keys(env))if(key.startsWith("SEMIO_STALE_REEXEC")||key==="SEMIO_SCRIPT_PROCESS_INVOCATION")delete env[key];
 const run=Bun.spawnSync([process.execPath,script,"dev","playground","sourcing","react","prototype","--source-cut"],{env:env as Record<string,string>,stderr:"pipe",stdout:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(7);
 const rows=readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(rows.length).toBe(5);
 expect(rows.map(row=>row.attempt)).toEqual([0,1,2,3,4]);
 const supervisor=rows[0].pid;
 expect(rows.slice(1).every(row=>row.ppid===supervisor),"every replacement is a direct child of the first process").toBe(true);
 expect(rows.slice(1).every(row=>row.argv.at(-1)==="--source-cut="+fixture.chain.digest)).toBe(true);
 expect(readdirSync(tmpdir()).filter(name=>name.startsWith(policy.channelPrefix+supervisor+"-"))).toEqual([]);
 expect(stampSchema.$defs.Protocol.const.exitCode).toBe(75);
});

test("a host that waited on the sealed entry lock for hours and published nothing never resets the restart count, backs off, and ends exhausted; one that published does reset",async()=>{
 const run=async(published:boolean)=>{
  let environment:Record<string,string|undefined>={SEMIO_LANGUAGE:"en"},clock=0;const sleeps:number[]=[],calls:{environment:Record<string,string|undefined>}[]=[];
  const launch=async(row:{environment:Record<string,string|undefined>})=>{calls.push(row);return 0;};
  let status="reexecuted",count=0;
  while(status==="reexecuted"&&count<protocol.maximumReexecutions*3){
   const outcome=await runWithStaleReexecV1(async()=>{throw staleImplementationV1("Stale loaded exact Source reader; restart required");},{environment,argv:["bun","/repo/script.ts","service","host"],execPath:"bun",execArgv:[],launch,write:()=>undefined,outermost:true,now:()=>clock,ranMilliseconds:protocol.progressMilliseconds*6,progressed:()=>published,sleep:async milliseconds=>{sleeps.push(milliseconds);}});
   status=outcome.status;count++;clock+=protocol.progressMilliseconds*6;environment=calls.at(-1)?.environment??environment;
  }
  return{status,count,sleeps};
 };
 const idle=await run(false);
 expect(idle.status).toBe("exhausted");expect(idle.count).toBe(protocol.maximumReexecutions+1);
 expect(idle.sleeps).toEqual(protocol.restartFailure.backoffMs.slice(1,protocol.maximumReexecutions).filter(delay=>delay>0));
 const busy=await run(true);
 expect(busy.status).toBe("reexecuted");
});

test("an edit escaping a live sealed call retains its identity and does not request replacement",async()=>{
 const failure=concurrentEditV1("busy","/fixture/sealed.ts");
 let replacement=0;
 const settings={environment:{SEMIO_LANGUAGE:"en"},outermost:true,argv:["bun","/repo/script.ts"],execArgv:[],execPath:"bun",launch:async()=>{replacement++;return 0;},write:()=>{},sleep:async()=>{},parentPid:0};
 const sealed=runWithStaleReexecV1(()=>runSealedPhaseV1(async()=>{
  await Promise.resolve();
  expect(sealedPhaseV1()).toBe(true);
  throw failure;
 }),settings);
 expect(sealedPhaseV1()).toBe(false);
 expect(await sealed.catch(error=>error)).toBe(failure);
 expect(replacement).toBe(0);
 const ordinary=await runWithStaleReexecV1(async()=>{throw concurrentEditV1("busy","/fixture/ordinary.ts");},settings);
 expect(ordinary.status).toBe("reexecuted");
 expect(replacement).toBe(1);
});
