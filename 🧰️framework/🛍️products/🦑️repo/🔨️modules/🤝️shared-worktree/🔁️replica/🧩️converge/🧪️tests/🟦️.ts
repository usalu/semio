/** 🧩️ Contract: a machine that differs from the fleet in a field that is not a shared file names the remedy per field, applies the ones it can apply itself (private exclude rules are moved away), states the result in `converge.json` and says it in both languages; and a self-check report with a member that the daemon does not know is never refused (language-agnostic cases, checked against an independent Python oracle).
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{clearInfoExcludeV1}from"../../../🌿️git/🟦️.ts";
import{requireResilienceShapeV1,runSelfCheckV1,selfCheckCoreV1}from"../../../🛡️resilience/🟦️.ts";
import{CONVERGE_POLICY_V1 as policy,convergeJudgementOfV1,convergePlanV1,convergeRecordV1,convergeStatusV1,convergeTextV1,createConvergeV1,readConvergeV1,writeConvergeV1,type ConvergeCleared,type ConvergeEventV1,type ConvergeRecordV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const NOW=1_000_000_000_000,ajv=new Ajv({strict:false,allowUnionTypes:true}),validRecord=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"});
const scratch=():string=>mkdtempSync(join(tmpdir(),"converge-"));
const RULES:ConvergeCleared={rules:["*.log","node_modules/","/tmp-m06"],kept:".cache/f/lost/0001-info-exclude"};

type Harness=Readonly<{converge:ReturnType<typeof createConvergeV1>;said:ConvergeEventV1[];published:ConvergeRecordV1[];clock:{now:number};queue:(ConvergeCleared|null|Error)[]}>;
function harness():Harness{
 const clock={now:NOW},said:ConvergeEventV1[]=[],published:ConvergeRecordV1[]=[],queue:(ConvergeCleared|null|Error)[]=[];
 const converge=createConvergeV1({origin:"g1-m06",now:()=>clock.now,clear:async()=>{const next=queue.shift()??null;if(next instanceof Error)throw next;return next;},publish:async record=>{published.push(record);},say:event=>{said.push(event);}});
 return {converge,said,published,clock,queue};
}

test("the fixture satisfies the closed schema",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every case maps the differing fields to the remedies, the rows and the status of the fixture",()=>{
 for(const row of fixture.plans){
  const rows=convergePlanV1({fields:row.differs,exclude:row.exclude as "present"|"absent",pending:row.pending as "refused"|"none"});
  expect(rows,row.id).toEqual(row.remedies as never);
  expect(convergeStatusV1(rows,row.healed===true),row.id).toBe(row.status as never);
 }
});

test("the independent Python oracle agrees with the fixture",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.status,result.stdout+result.stderr).toBe(0);
});

test("every texts catalogue entry exists in both languages and every remedy has a detail text",()=>{
 const messages=schema.definitions.Messages.const.messages as Record<string,{en:string;de:string}>;
 for(const [key,row] of Object.entries(messages)){expect(row.en.length,key).toBeGreaterThan(0);expect(row.de.length,key).toBeGreaterThan(0);}
 for(const remedy of policy.remedies)expect(messages[`detail.${remedy}`],remedy).toBeDefined();
 expect(convergeTextV1("notice.converged",{})).toContain(" / ");
});

test("m06: private exclude rules are cleared once, named in the record and the event, and the machine reports converged when the fleet agrees again",async()=>{
 const h=harness();
 h.queue.push(RULES);
 const first=await h.converge.judge({fields:["guards.infoExclude","guards.trackedIgnored"],refused:null});
 expect(first.status).toBe("healing");
 expect(first.items).toHaveLength(1);
 expect(first.items[0]).toMatchObject({remedy:"clear-exclude",auto:true,healed:true,paths:RULES.rules,fields:["guards.infoExclude","guards.trackedIgnored"]});
 expect(first.items[0]!.detail).toContain("*.log");
 expect(validRecord(first),JSON.stringify(validRecord.errors)).toBe(true);
 expect(h.said).toHaveLength(1);
 expect(h.said[0]).toMatchObject({event:"repaired",stage:"converge",reason:"clear-exclude",path:RULES.kept,count:3});
 expect(h.said[0]!.message).toContain("*.log");expect(h.said[0]!.message).toContain(" / ");
 h.clock.now+=30_000;
 const stale=await h.converge.judge({fields:["guards.infoExclude","guards.trackedIgnored"],refused:null});
 expect(stale.status).toBe("healing");
 expect(h.published).toHaveLength(1);
 h.clock.now+=30_000;
 const done=await h.converge.judge({fields:[],refused:null});
 expect(done.status).toBe("converged");
 expect(done.items).toEqual([]);
 expect(h.published).toHaveLength(2);
 expect(h.said.map(event=>event.reason)).toEqual(["clear-exclude","converged"]);
});

test("rules that appear after the start are cleared by the tend, at most once per tend interval, and an unchanged record is only repeated by the heartbeat",async()=>{
 const h=harness();
 await h.converge.tend();
 expect(h.published).toHaveLength(0);
 h.clock.now+=policy.tendMilliseconds-1;h.queue.push(RULES);
 await h.converge.tend();
 expect(h.queue).toHaveLength(1);
 h.clock.now+=1;
 await h.converge.tend();
 expect(h.queue).toHaveLength(0);
 expect(h.published).toHaveLength(1);
 expect(h.published[0]!.items[0]).toMatchObject({remedy:"clear-exclude",healed:true});
 h.clock.now+=policy.tendMilliseconds;h.queue.push(null);
 await h.converge.tend();
 const same=await h.converge.judge({fields:["guards.infoExclude"],refused:null});
 expect(same.status).toBe("healing");
 expect(h.published).toHaveLength(1);
 h.clock.now+=policy.heartbeatMilliseconds;
 await h.converge.judge({fields:["guards.infoExclude"],refused:null});
 expect(h.published).toHaveLength(2);
});

test("tracked files under an ignore rule without private rules are reported as blocked, not cleared",async()=>{
 const h=harness();
 const record=await h.converge.judge({fields:["guards.trackedIgnored"],refused:null});
 expect(record.status).toBe("blocked");
 expect(record.items[0]).toMatchObject({remedy:"report-tracked-ignored",auto:false,healed:false,paths:[]});
 expect(h.said).toHaveLength(1);
 expect(h.said[0]!.reason).toBe("report-tracked-ignored");
 await h.converge.judge({fields:["guards.trackedIgnored"],refused:null});
 expect(h.said).toHaveLength(1);
});

test("m07: a refused code verdict is named with the digest and the reason, blocked, and said once",async()=>{
 const h=harness(),code="3b3ffd7fccb1b5204f8f984449e685c45e81547c981d208a8c9882b0426694a7";
 const record=await h.converge.judge({fields:["code"],refused:{code,reason:"self-check exited with 1: SyntaxError"}});
 expect(record.status).toBe("blocked");
 expect(record.items[0]).toMatchObject({remedy:"code-refused",auto:false,fields:["code"]});
 expect(record.items[0]!.detail).toContain("3b3ffd7fccb1");expect(record.items[0]!.detail).toContain("SyntaxError");
 expect(validRecord(record),JSON.stringify(validRecord.errors)).toBe(true);
 await h.converge.judge({fields:["code"],refused:{code,reason:"self-check exited with 1: SyntaxError"}});
 expect(h.said).toHaveLength(1);
});

test("a port that throws never stops the loop: a failing clear leaves the plan, a failing publish is retried at the next judgement",async()=>{
 const h=harness();
 h.queue.push(new Error("EACCES"));
 const record=await h.converge.judge({fields:["guards.infoExclude"],refused:null});
 expect(record.status).toBe("waiting");
 expect(record.items[0]).toMatchObject({remedy:"clear-exclude",healed:false});
 let fail=true;const published:ConvergeRecordV1[]=[];
 const converge=createConvergeV1({origin:"g1-m06",now:()=>NOW,clear:async()=>null,publish:async next=>{if(fail)throw Error("store down");published.push(next);},say:()=>{}});
 await converge.judge({fields:["manifest"],refused:null});
 fail=false;
 await converge.judge({fields:["manifest"],refused:null});
 expect(published).toHaveLength(1);
});

test("the verdict of the fleet is read as the fields of a diverged row, other verdicts name none",()=>{
 const row=(verdict:string,differs:string[])=>({originId:"g1-m06",verdict,differs});
 const report=(rows:unknown[])=>({version:1,ok:false,freshSeconds:60,rows,differing:[],warnings:[]}) as never;
 expect(convergeJudgementOfV1(report([row("diverged",["code"])]),"g1-m06",null)).toEqual({fields:["code"],refused:null});
 expect(convergeJudgementOfV1(report([row("lagging",[])]),"g1-m06",null).fields).toEqual([]);
 expect(convergeJudgementOfV1(report([row("diverged",["code"])]),"g1-m07",null).fields).toEqual([]);
 expect(convergeJudgementOfV1(report([]),"g1-m06",{code:"a".repeat(64),ok:false,reason:"x"}).refused).toEqual({code:"a".repeat(64),reason:"x"});
 expect(convergeRecordV1("g1-m06",NOW,{fields:[],refused:null},null).status).toBe("converged");
});

test("the record is stated in the store and in the worktree and read back",async()=>{
 const store=scratch(),tree=scratch();
 try{
  const record=convergeRecordV1("g1-m06",NOW,{fields:["guards.infoExclude"],refused:null},RULES);
  await writeConvergeV1(store,tree,record);
  expect(await readConvergeV1(store,"g1-m06")).toEqual(JSON.parse(JSON.stringify(record)));
  expect(JSON.parse(readFileSync(join(tree,".cache","f",policy.localName),"utf8")).status).toBe("healing");
  expect(await readConvergeV1(store,"g1-m07")).toBeUndefined();
 }finally{rmSync(store,{recursive:true,force:true});rmSync(tree,{recursive:true,force:true});}
});

test("clearInfoExcludeV1 moves the private rules into .cache/f/lost, leaves a comment, and does nothing when there are none",async()=>{
 const tree=scratch();
 try{
  mkdirSync(join(tree,".git","info"),{recursive:true});
  const file=join(tree,".git","info","exclude");
  writeFileSync(file,"# comment\n\n*.log\n  node_modules/  \n");
  const cleared=await clearInfoExcludeV1(tree);
  expect(cleared?.rules).toEqual(["*.log","node_modules/"]);
  expect(readFileSync(cleared!.kept,"utf8")).toContain("*.log");
  expect(readFileSync(file,"utf8").split("\n").filter(line=>line!==""&&!line.startsWith("#"))).toEqual([]);
  expect(await clearInfoExcludeV1(tree)).toBeNull();
  rmSync(file);
  expect(await clearInfoExcludeV1(tree)).toBeNull();
  expect(existsSync(file)).toBe(false);
 }finally{rmSync(tree,{recursive:true,force:true});}
});

const fake=async(line:unknown)=>runSelfCheckV1({command:process.execPath,args:["-e","console.log(process.env.REPORT)"],cwd:tmpdir(),timeoutMs:60_000,environment:{REPORT:JSON.stringify(line)}});

test("every self-check report of the fixture is accepted or refused as the oracle says, and an unknown member of a newer child never turns an exit 0 into a failure",async()=>{
 for(const row of fixture.reports){
  const result=await fake(row.line),line=row.line as {ok:boolean;error:string|null};
  expect(result.ok,row.id).toBe(row.accepted&&line.ok);
  if(row.accepted&&!line.ok)expect(result.reason,row.id).toContain(line.error??"");
  if(!row.accepted)expect(result.digest,row.id).toBeNull();
 }
 expect(selfCheckCoreV1({ok:true,future:1})).toEqual({ok:true});
 expect(selfCheckCoreV1("text")).toBe("text");
 expect(()=>requireResilienceShapeV1("SelfCheck",{...fixture.reports[0]!.line,skipped:[]},"x")).not.toThrow();
});

test("the incident: the real self-check of this code is accepted by the daemon check that runs it in a fresh process",async()=>{
 const result=await runSelfCheckV1({command:process.execPath,args:[join(import.meta.dirname,"..","..","📜️script.ts"),"self-check","--language","en"],cwd:tmpdir(),timeoutMs:170_000});
 expect(result.reason).toBe("");
 expect(result.ok).toBe(true);
 expect(result.digest).toMatch(/^[0-9a-f]{64}$/u);
},180_000);
