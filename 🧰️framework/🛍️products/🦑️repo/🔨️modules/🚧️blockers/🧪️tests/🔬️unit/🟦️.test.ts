/** 🔬️ Bun tests of the TypeScript blockers twin: the Python oracle's expected answers, the oracle's `jsonschema` judgement of every line the twin writes, byte compatibility with the native `repo` binary (Rust writes, TypeScript reads and lists identically, TypeScript writes, Rust replays) and the shared lock.
 * @see ../🧫️fixtures/🔬️expected.json */
import {describe,expect,setDefaultTimeout,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {Blockers,fingerprint,jaccard,normalize,tokens,valueJson} from "../../🟦️.ts";
import {runBlockerCommand} from "../../⌨️command/🟦️.ts";
import {acquire} from "../../🗄️store/🔒️ownership/🟦️.ts";
import {Store,StoreError,checksum} from "../../🗄️store/🟦️.ts";
import {createHash} from "node:crypto";
import {allRows,eventsByOrigin,fixtureFile,queried,runScenario} from "../🧰️support/🖥️host/🟦️.ts";
import {located} from "../🧰️support/🔬️steps/🟦️.ts";

setDefaultTimeout(60_000);
const spec=fixtureFile("📥️scenarios.json"),expected=fixtureFile("🔬️expected.json");
const module_=join(import.meta.dirname,"..","..");
const temporary=():string=>{const root=mkdtempSync(join(tmpdir(),"blockers-ts-"));mkdirSync(join(root,".git"));return root;};
const NATIVE=process.env.SEMIO_BLOCKERS_NATIVE_REPO??"";
const native=NATIVE!==""&&existsSync(NATIVE);
const python=(...args:string[])=>spawnSync(requireTestToolV1("python"),["-I",...args],{encoding:"utf8",env:{...process.env,PYTHONDONTWRITEBYTECODE:"1"}});
const sample=(summary:string)=>({agent:"xt",summary,category:"build",severity:"blocking",suggestion:{summary:"fix it",kind:"fix",scope:"fleet"},area:"cargo"});

describe("the TypeScript twin equals the Python oracle",()=>{
 test("fingerprints, tokens and similarity",()=>{
  expect(spec.fingerprints.map((item:any)=>({normalizedArea:normalize(item.area),normalizedSummary:normalize(item.summary),tokens:tokens(item.summary),fingerprint:fingerprint(item.category,item.area.trim(),item.summary)}))).toEqual(expected.fingerprints);
  expect(spec.similarity.map((pair:[string,string])=>({jaccard:jaccard(tokens(pair[0]),tokens(pair[1]))}))).toEqual(expected.similarity);
 });
 for(const id of ["dedupe","ranking","lifecycle","replay"]){
  test(`scenario ${id}: steps, queries, rows, warnings and events`,()=>{
   const root=mkdtempSync(join(tmpdir(),"blockers-ts-scenario-")),{found,results,reader,now}=runScenario(spec,id,root),want=expected.scenarios.find((item:any)=>item.id===id);
   expect(JSON.parse(JSON.stringify(results))).toEqual(want.steps);
   expect(queried(found,reader,now)).toEqual(want.queries);
   expect(JSON.parse(JSON.stringify(allRows(reader,now)))).toEqual(want.rows);
   expect(located(reader.warnings())).toEqual(want.warnings);
   expect(JSON.parse(JSON.stringify(eventsByOrigin(reader)))).toEqual(want.events);
   rmSync(root,{recursive:true,force:true});
  });
 }
});

describe("the shared model vocabulary",()=>{
 test("the command accepts the latest models as a value and as a switch",()=>{
  for(const llm of ["opus-5-6","sonnet-5-6"])for(const flags of [["--llm",llm],[`--${llm}`]]){
   const root=temporary();let err="";
   const code=runBlockerCommand(["report","--summary","Cargo build hangs on lock","--severity","blocking","--category","build","--suggestion","fix it","--suggestion-kind","fix","--scope","local","--agent","a","--json",...flags],{cwd:root,root,environment:{SEMIO_FLEET_ORIGIN:"xtest"},sinks:{out:()=>{},err:text=>{err+=text;}}});
   expect({flags,err,code}).toEqual({flags,err:"",code:0});
   expect(readFileSync(join(new Blockers(root,"xtest").directory,"xtest.jsonl"),"utf8")).toContain(`"llm":"${llm}"`);
   rmSync(root,{recursive:true,force:true});
  }
 });
});

describe("the written log is a valid semio.event/1 log",()=>{
 test("the Python oracle judges every line the twin appends",()=>{
  const root=temporary(),handle=new Blockers(root,"xtest");
  const first=handle.report({...sample("Cargo build hangs on lock"),evidence:["a","b"],ticket:"26/12/17/X",client:"claude-code",llm:"sonnet-5-5"});
  handle.report({...sample("The cargo build lock hangs"),agent:"other",detail:"again"});
  handle.report({...sample("Disk full on build host"),category:"capacity"});
  handle.triage({agent:"coord",blocker:first.blocker.id,decision:"accepted",priority:"p1",ticket:"26/12/17/Y"});
  handle.triage({agent:"coord",blocker:"xtest-3",decision:"duplicate",duplicateOf:first.blocker.id});
  handle.resolve({agent:"coord",blocker:first.blocker.id,resolution:"done"});
  const judged=python(join(module_,"🔮️oracles","🧾️lines.py"),join(handle.directory,"xtest.jsonl"));
  expect(judged.stderr).toBe("");
  expect(judged.status).toBe(0);
  rmSync(root,{recursive:true,force:true});
 });
 test("a torn append is recovered like the Rust store recovers it",()=>{
  const root=temporary(),handle=new Blockers(root,"xtest");
  handle.report(sample("Cargo build hangs on lock"));
  const log=join(handle.directory,"xtest.jsonl"),good=readFileSync(log);
  writeFileSync(log,Buffer.concat([good,Buffer.from("{\"schema\":\"semio.event/1\",\"sequ")]));
  writeFileSync(`${log}.stage`,JSON.stringify({schema:"semio.event.stage/1",priorExists:true,priorSize:good.length,priorChecksum:require("node:crypto").createHash("sha256").update(good).digest("hex"),batchSize:40,batchChecksum:"0".repeat(64)})+"\n");
  expect(handle.list({},Date.now()).blockers.map(row=>row.id)).toEqual(["xtest-1"]);
  expect(readFileSync(log).equals(good)).toBe(true);
  expect(existsSync(`${log}.stage`)).toBe(false);
  rmSync(root,{recursive:true,force:true});
 });
});

describe("stale committed append stages",()=>{
 const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"../../../📡️events/🧪️tests/🧫️fixtures/🗄️stale-stage.json"),"utf8"));
 const digest=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
 for(const row of fixture.cases) test(row.id,()=>{
  const root=temporary(),path=join(root,"events.jsonl"),store=new Store(path);
  try{
   store.append([{id:"first",kind:"recorded",data:'{"n":1}'}]);const first=readFileSync(path);
   store.append([{id:"second",kind:"recorded",data:'{"n":2}'}]);const second=readFileSync(path);
   store.append([{id:"third",kind:"recorded",data:'{"n":3}'}]);const full=readFileSync(path);
   let content=full,priorSize=first.length,batchSize=second.length-first.length;
   if(row.mutation==="truncated")content=full.subarray(0,full.length-1);
   if(row.mutation==="utf8"){content=Buffer.from(full);content[second.length+2]=255;}
   if(row.mutation==="duplicate-key")content=Buffer.concat([second,Buffer.from(full.subarray(second.length).toString().replace('{"schema":','{"schema":"semio.event/1","schema":'))]);
   if(["sequence","duplicate","checksum"].includes(row.mutation)){
    const event=JSON.parse(full.subarray(second.length).toString());
    if(row.mutation==="sequence")event.sequence=4;
    if(row.mutation==="duplicate")event.id="first";
    event.checksum=checksum({schema:event.schema,sequence:event.sequence,id:event.id,kind:event.kind,data:JSON.stringify(event.data)});
    if(row.mutation==="checksum")event.checksum="0".repeat(64);
    content=Buffer.concat([second,Buffer.from(JSON.stringify(event)+"\n")]);
   }
   if(row.mutation==="boundary")priorSize--;
   const stage={schema:"semio.event.stage/1",priorExists:true,priorSize,priorChecksum:digest(content.subarray(0,priorSize)),batchSize,batchChecksum:digest(content.subarray(priorSize,priorSize+batchSize))};
   if(row.mutation==="prefix")stage.priorChecksum="0".repeat(64);
   if(row.mutation==="batch")stage.batchChecksum="0".repeat(64);
   writeFileSync(path,content);writeFileSync(`${path}.stage`,JSON.stringify(stage)+"\n");writeFileSync(`${path}.stage.next`,"preserve");
   if(row.recover){expect(store.replay()?.length).toBe(3);expect(existsSync(`${path}.stage`)).toBe(false);}
   else{let checks=0;const interrupt=row.mutation==="cancel"?{cancelled:()=>++checks>=6}:undefined;let failure:unknown;try{store.replay(interrupt);}catch(error){failure=error;}expect(failure).toBeInstanceOf(StoreError);expect((failure as StoreError).code).toBe(interrupt?"cancelled":"corrupt");if(interrupt)expect(checks).toBeGreaterThanOrEqual(6);expect(existsSync(`${path}.stage`)).toBe(true);}
   expect(readFileSync(`${path}.stage.next`,"utf8")).toBe("preserve");expect(readFileSync(path)).toEqual(content);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});

describe("the lock sidecar serializes writers",()=>{
 test("a held lock makes a second acquirer wait and a cancelled one stop",()=>{
  const root=temporary(),log=join(root,"x.jsonl"),held=acquire(log,true)!;
  let polls=0;
  expect(()=>acquire(log,true,{cancelled:()=>++polls>3})).toThrow("cancelled");
  held.release();
  acquire(log,true)!.release();
  expect(existsSync(`${log}.lock`)).toBe(true);
  rmSync(root,{recursive:true,force:true});
 });
});

describe.skipIf(!native)("the TypeScript twin and the native repo binary share one log",()=>{
 const run=(cwd:string,...args:string[])=>spawnSync(NATIVE,["blocker",...args],{cwd,encoding:"utf8",env:{...process.env,SEMIO_FLEET_ORIGIN:"xtest"}});
 const comparable=(rows:any[])=>rows.map(row=>({...row,score:0}));
 test("Rust writes, TypeScript reads and lists the same rows; TypeScript writes, Rust replays",()=>{
  const root=temporary(),args=(summary:string,agent:string)=>["report","--summary",summary,"--severity","blocking","--category","build","--suggestion","fix it","--suggestion-kind","fix","--scope","fleet","--area","cargo","--agent",agent];
  expect(run(root,...args("Cargo build hangs on lock","rust-a")).status).toBe(0);
  expect(run(root,...args("Disk full on build host","rust-b"),"--evidence","a","--detail","d").status).toBe(0);
  expect(run(root,"triage","xtest-1","--decision","accepted","--priority","p2","--ticket","26/12/17/Z","--agent","rust-c").status).toBe(0);
  const handle=new Blockers(root,"xtest"),rust=JSON.parse(run(root,"list","--all","--json").stdout),twin=JSON.parse(valueJson({blockers:handle.list({},Date.now()).blockers,warnings:[]}));
  expect(comparable(twin.blockers)).toEqual(comparable(rust.blockers));
  expect(twin.blockers.map((row:any)=>Math.round(row.score))).toEqual(rust.blockers.map((row:any)=>Math.round(row.score)));
  handle.report({...sample("Cargo build hangs on lock"),agent:"ts-a"});
  handle.confirm({agent:"ts-b",blocker:"xtest-2",note:"again"});
  handle.resolve({agent:"ts-c",blocker:"xtest-2",resolution:"done"});
  const replayed=JSON.parse(run(root,"list","--all","--json").stdout);
  expect(replayed.warnings).toEqual([]);
  expect(comparable(replayed.blockers)).toEqual(comparable(JSON.parse(valueJson(handle.list({},Date.now()).blockers))));
  expect(python("-I",join(module_,"🔮️oracles","🧾️lines.py"),join(handle.directory,"xtest.jsonl")).status).toBe(0);
  rmSync(root,{recursive:true,force:true});
 });
 test("both implementations write the same bytes for the same command, up to time and checksum",()=>{
  const left=temporary(),right=temporary(),flags=["--summary","Cargo build hangs on lock","--severity","friction","--category","build","--suggestion","fix it","--suggestion-kind","fix","--scope","local","--agent","same","--evidence","a","--ticket","26/12/17/Z"];
  expect(run(left,"report",...flags).status).toBe(0);
  const script=join(module_,"📦️packages","🟦️typescript","📜️script.ts");
  expect(spawnSync(process.execPath,[script,"report",...flags],{cwd:right,encoding:"utf8",env:{...process.env,SEMIO_FLEET_ORIGIN:"xtest"}}).status).toBe(0);
  const line=(root:string)=>readFileSync(join(root,".🧬semio","🦑️repo","🚧️blockers","xtest.jsonl"),"utf8").replace(/"at":\d+/u,"\"at\":0").replace(/"checksum":"[0-9a-f]+"/u,"\"checksum\":\"\"");
  expect(line(right)).toBe(line(left));
  rmSync(left,{recursive:true,force:true});rmSync(right,{recursive:true,force:true});
 });
 test("a TypeScript lock holder makes the Rust appender wait on the same sidecar",async()=>{
  const root=temporary(),handle=new Blockers(root,"xtest");
  handle.report(sample("Cargo build hangs on lock"));
  const log=join(handle.directory,"xtest.jsonl"),hold=`import {acquire} from ${JSON.stringify(join(module_,"🗄️store","🔒️ownership","🟦️.ts"))};const held=acquire(${JSON.stringify(log)},true)!;console.log("held");await Bun.sleep(1500);held.release();`;
  const holder=spawn(process.execPath,["-e",hold],{stdio:["ignore","pipe","inherit"]});
  await new Promise<void>(accept=>holder.stdout!.once("data",()=>accept()));
  const started=Date.now(),done=await new Promise<number|null>(accept=>spawn(NATIVE,["blocker","confirm","xtest-1","--agent","rust"],{cwd:root,env:{...process.env,SEMIO_FLEET_ORIGIN:"xtest"},stdio:"ignore"}).on("exit",accept));
  expect(done).toBe(0);
  expect(Date.now()-started).toBeGreaterThanOrEqual(1000);
  expect(handle.show("xtest-1",Date.now()).confirmations).toBe(1);
  rmSync(root,{recursive:true,force:true});
 });
 test("concurrent Rust and TypeScript appenders of one origin keep one gapless valid log",async()=>{
  const root=temporary(),handle=new Blockers(root,"xtest"),script=join(module_,"📦️packages","🟦️typescript","📜️script.ts");
  handle.report(sample("Cargo build hangs on lock"));
  const environment={...process.env,SEMIO_FLEET_ORIGIN:"xtest"},codes=await Promise.all(Array.from({length:8},(_,index)=>new Promise<number|null>(accept=>(index%2===0?spawn(NATIVE,["blocker","confirm","xtest-1","--agent",`rust-${index}`],{cwd:root,env:environment,stdio:"ignore"}):spawn(process.execPath,[script,"confirm","xtest-1","--agent",`ts-${index}`],{cwd:root,env:environment,stdio:"ignore"})).on("exit",accept))));
  expect(codes).toEqual(Array(8).fill(0));
  expect(handle.show("xtest-1",Date.now()).confirmations).toBe(8);
  expect(python("-I",join(module_,"🔮️oracles","🧾️lines.py"),join(handle.directory,"xtest.jsonl")).status).toBe(0);
  rmSync(root,{recursive:true,force:true});
 });
 test("every verb answers the same human and JSON bytes through the command entry",()=>{
  const rust=temporary(),twin=temporary(),flags=["--severity","degrading","--category","test","--suggestion","fix","--suggestion-kind","process","--scope","fleet","--agent","a"];
  const both=(root:string,runner:"rust"|"twin",...args:string[])=>{
   if(runner==="rust"){const done=run(root,...args);return {out:done.stdout,err:done.stderr,code:done.status};}
   let out="",err="";
   const code=runBlockerCommand(args,{cwd:root,root,environment:{...process.env,SEMIO_FLEET_ORIGIN:"xtest"},sinks:{out:text=>{out+=text;},err:text=>{err+=text;}}});
   return {out,err,code};
  };
  const normalize=(text:string)=>text.replace(/"(firstAt|lastAt)":\d+/gu,"\"$1\":0").replace(/"score":[0-9.e-]+/gu,"\"score\":0").replace(/ +\d+\.\d  /gu," 0.0  ");
  for(const args of [["report","--summary","Flaky test of the replica",...flags],["report","--summary","Flaky test of the replica again",...flags.map(flag=>flag==="degrading"?"friction":flag),"--json"],["list"],["list","--all","--json"],["show","xtest-1"],["show","xtest-9"],["confirm","xtest-1","--agent","b","--json"],["triage","xtest-1","--decision","accepted","--agent","c"],["triage","xtest-1","--decision","accepted","--priority","p1","--agent","c","--ticket","26/12/17/Q"],["resolve","xtest-1","--resolution","ok","--agent","c"],["resolve","xtest-1","--resolution","ok","--agent","c"],["list","--status","nope"],["report","--severity","blocking"]]){
   const want=both(rust,"rust",...args),got=both(twin,"twin",...args);
   expect({args,out:normalize(got.out),err:got.err,code:got.code}).toEqual({args,out:normalize(want.out),err:want.err,code:want.code});
  }
  rmSync(rust,{recursive:true,force:true});rmSync(twin,{recursive:true,force:true});
 });
});

describe("the human table speaks one language",()=>{
 const twin=(root:string,environment:Record<string,string>,...args:string[])=>{let out="",err="";const code=runBlockerCommand(args,{cwd:root,root,environment:{SEMIO_FLEET_ORIGIN:"xtest",...environment},sinks:{out:text=>{out+=text;},err:text=>{err+=text;}}});return {out,err,code};};
 test("only the resolved language is printed, the flag wins, and an unoffered language is refused for both implementations",()=>{
  const root=temporary();
  const flags=["--summary","Flaky test of the replica","--severity","degrading","--category","test","--suggestion","fix","--suggestion-kind","process","--scope","fleet","--agent","a"];
  expect(twin(root,{SEMIO_LANGUAGE:"en"},"report",...flags).code).toBe(0);
  const english=twin(root,{SEMIO_LANGUAGE:"en"},"list"),german=twin(root,{SEMIO_LANGUAGE:"en"},"list","--language=de"),variable=twin(root,{SEMIO_LANGUAGE:"de"},"show","xtest-1");
  expect(english.out.split("\n")[0]).toContain("SEVERITY");expect(english.out).not.toContain("SCHWERE");expect(english.out).not.toContain("KATEGORIE");
  expect(german.out.split("\n")[0]).toContain("SCHWERE");expect(german.out).not.toContain("SEVERITY");expect(german.out).not.toContain("no blockers");
  expect(variable.out.split("\n")[0]).toContain("KATEGORIE");expect(variable.out).not.toContain("SEVERITY");
  expect(twin(root,{SEMIO_LANGUAGE:"en"},"list","--status","resolved").out.trim()).toBe("no blockers");
  expect(twin(root,{SEMIO_LANGUAGE:"de"},"list","--status","resolved").out.trim()).toBe("keine Blocker");
  const refused=twin(root,{SEMIO_LANGUAGE:"xx"},"list");
  expect(refused.code).toBe(1);expect(refused.out).toBe("");expect(refused.err).toContain("xx");
  expect(twin(root,{SEMIO_LANGUAGE:"xx"},"report",...flags).code).toBe(1);
  expect(twin(root,{SEMIO_LANGUAGE:"xx"},"list","--json").code).toBe(0);
  if(native){
   const rust=(language:string,...args:string[])=>spawnSync(NATIVE,["blocker",...args],{cwd:root,encoding:"utf8",env:{...process.env,SEMIO_FLEET_ORIGIN:"xtest",SEMIO_LANGUAGE:language}});
   const same=(language:string,...args:string[])=>{const want=rust(language,...args),got=twin(root,{SEMIO_LANGUAGE:language},...args);expect({out:got.out,code:got.code}).toEqual({out:want.stdout,code:want.status});};
   same("en","list");same("de","list");same("de","show","xtest-1");same("en","list","--status","resolved");
   const nothing=rust("xx","list");expect(nothing.status).not.toBe(0);expect(nothing.stdout).toBe("");
  }
  rmSync(root,{recursive:true,force:true});
 });
});
