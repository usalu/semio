/** 🪟️ Contract: the wait of a long command ends as soon as the failing files it could read are quiet (nobody edits them), never after a fixed timer; it names what it waits on, stays bounded, and never asks the host for capacity (language-agnostic cases checked against an independent Python oracle, schema-closed vectors, fake clock, real file status).
 * @see ../🟦️.ts `editHealthQuietInV1`
 * @see ../⏳️wait/🟦️.ts `waitForHealthyTreeV1` */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{EDIT_HEALTH_POLICY_V1 as policy,awaitHealthyTreeV1,editHealthQuietInV1,foldEditHealthV1,type EditHealthRecordV1,type EditHealthScopeV1}from"../🟦️.ts";
import{editHealthWrittenAtV1,waitForHealthyTreeV1}from"../⏳️wait/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import vectors from"./🔣️settle.json"with{type:"json"};

const NOW=1_000_000_000_000,SECOND=1000;
const lanesOf=(files:readonly string[],at:number,since:number):EditHealthRecordV1=>({version:1,origin:"m1",atMs:at,status:"broken",lanes:[{lane:"typescript",status:"broken",atMs:at,sinceMs:since,agent:"H1",files,diagnostics:[],reason:""}]});

test("the vectors satisfy the closed schema, the policy declares the settle window of 60 s below the wait ceiling, and both languages exist",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/SettleFixture"});
 expect(check(vectors),JSON.stringify(check.errors)).toBe(true);
 expect(policy.settleMilliseconds).toBe(60000);expect(policy.settleMilliseconds).toBeLessThan(policy.maximumWaitMilliseconds);
 const messages=schema.definitions.Messages.const.messages as Record<string,{en:string;de:string}>;
 for(const key of["defer.settling","defer.settled"]){expect(messages[key]!.en.length).toBeGreaterThan(10);expect(messages[key]!.de.length).toBeGreaterThan(10);}
});

test("the time until the failing files are quiet equals the independent Python oracle on every vector",()=>{
 const oracle=spawnSync("python3",[join(import.meta.dir,"🐍️settle.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=vectors.cases.map(row=>[row.id,row.quietInMs]);
 expect(JSON.parse(oracle.stdout)).toEqual(expected);
 expect(vectors.cases.map(row=>[row.id,editHealthQuietInV1(row.records as EditHealthRecordV1[],row.nowMs,file=>(row.written as Record<string,number>)[file])])).toEqual(expected);
});

test("a quiet broken tree no longer waits: before 120 s, after 0 s; an edit in progress waits only until it is quiet and names what it waits on",async()=>{
 let clock=NOW;const lines:string[]=[];
 const base={now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;},say:(line:string)=>{lines.push(line);},languages:["en","de"]};
 const quiet=async()=>[lanesOf(["a.ts"],clock,NOW-300*SECOND)];
 expect(await awaitHealthyTreeV1({...base,read:quiet})).toBe("gave-up");
 const before=clock-NOW;expect(before).toBeGreaterThanOrEqual(policy.maximumWaitMilliseconds);
 clock=NOW;lines.length=0;
 expect(await awaitHealthyTreeV1({...base,read:quiet,written:()=>NOW-120*SECOND})).toBe("settled");
 expect(clock-NOW).toBe(0);expect(lines).toHaveLength(1);expect(lines[0]).toContain("quiet for 60 s");expect(lines[0]).toContain("seit 60 s ruhig");
 clock=NOW;lines.length=0;
 expect(await awaitHealthyTreeV1({...base,read:quiet,written:()=>NOW-20*SECOND})).toBe("settled");
 const during=clock-NOW;expect(during).toBeGreaterThanOrEqual(40*SECOND);expect(during).toBeLessThan(40*SECOND+policy.pollMilliseconds);
 expect(lines[0]).toContain("m1's broken edit of a.ts (edited by H1)");expect(lines[1]).toContain("waiting up to 40 s for the edit of a.ts to go quiet (last written 20 s ago)");expect(lines[1]).toContain("warte bis zu 40 s");
 expect(lines.at(-1)).toContain("starting without waiting");
});

test("a peer that keeps writing extends the wait, a repair ends it at once, the ceiling stays, and a cancel stops it",async()=>{
 let clock=NOW;const lines:string[]=[];
 const base={now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;},say:(line:string)=>{lines.push(line);},languages:["en"]};
 const read=async()=>[lanesOf(["a.ts"],clock,NOW-300*SECOND)];
 expect(await awaitHealthyTreeV1({...base,read,written:()=>Math.min(clock,NOW+30*SECOND)})).toBe("settled");
 expect(clock-NOW).toBeGreaterThanOrEqual(90*SECOND);expect(clock-NOW).toBeLessThan(90*SECOND+policy.pollMilliseconds);
 clock=NOW;lines.length=0;
 expect(await awaitHealthyTreeV1({...base,read,written:()=>clock})).toBe("gave-up");
 expect(clock-NOW).toBeGreaterThanOrEqual(policy.maximumWaitMilliseconds);expect(lines.at(-1)).toContain("starting anyway");
 clock=NOW;let reads=0;
 const healed=foldEditHealthV1(undefined,"m1","typescript",{status:"ok",files:[]},"H1",NOW+1);
 expect(await awaitHealthyTreeV1({...base,read:async()=>reads++<1?[lanesOf(["a.ts"],clock,NOW-300*SECOND)]:[healed],written:()=>clock})).toBe("healthy");
 expect(clock-NOW).toBeLessThanOrEqual(policy.pollMilliseconds);
 const controller=new AbortController();controller.abort();
 expect(await awaitHealthyTreeV1({...base,read,written:()=>clock,signal:controller.signal})).toBe("cancelled");
});

test("a command with a proof ignores a peer editing an unrelated file, waits only for the reachable one that is being written, and reads no capacity",async()=>{
 let clock=NOW;const lines:string[]=[];
 const scope:EditHealthScopeV1={version:1,proof:"named-tests",lanes:{typescript:{files:["m/x/🧪️tests/🟦️.ts","shared/b.ts"],directories:["m/x"]}}};
 const base={root:"/r",operation:"test-file",paths:["m/x/🧪️tests/🟦️.ts"],languages:["en"],say:(line:string)=>{lines.push(line);},now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;},scope};
 const unrelated=async()=>[lanesOf(["other/z.ts"],clock,NOW-1*SECOND)];
 expect(await waitForHealthyTreeV1({...base,environment:{},read:unrelated,written:()=>clock})).toBe("healthy");
 expect(clock-NOW).toBe(0);expect(lines).toEqual([]);
 const reachable=async()=>[lanesOf(["shared/b.ts"],clock,NOW-300*SECOND)];
 expect(await waitForHealthyTreeV1({...base,environment:{},read:reachable,written:()=>NOW-90*SECOND})).toBe("settled");
 expect(clock-NOW).toBe(0);
 clock=NOW;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:reachable,written:()=>NOW-10*SECOND})).toBe("settled");
 expect(clock-NOW).toBeGreaterThanOrEqual(50*SECOND);expect(clock-NOW).toBeLessThan(50*SECOND+policy.pollMilliseconds);
 const source=await Bun.file(join(import.meta.dir,"..","⏳️wait","🟦️.ts")).text();
 expect(source).not.toMatch(/host-capacity|reserveRootCommandCapacity|withBuildCapacity/u);
});

test("the last write of a file is read from its status on this machine; a missing file, an absolute path and a path above the checkout have none",()=>{
 const root=mkdtempSync(join(tmpdir(),"edit-health-settle-"));
 try{
  writeFileSync(join(root,"a.ts"),"x");
  const written=editHealthWrittenAtV1(root),at=written("a.ts")!;
  expect(at).toBe(statSync(join(root,"a.ts")).mtimeMs);
  expect(written("gone.ts")).toBeUndefined();
  expect(written(join(root,"a.ts"))).toBeUndefined();
  expect(written("../a.ts")).toBeUndefined();expect(written("x\\..\\a.ts")).toBeUndefined();expect(written("C:/a.ts")).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
