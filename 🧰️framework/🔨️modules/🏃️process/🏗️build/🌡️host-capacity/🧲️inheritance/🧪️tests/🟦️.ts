/** 🧲️ Contract: a nested repo command that runs under a grant its ancestor holds borrows that grant (the grant variable names the nearest live grant of an ancestor process) instead of asking the machine for a grant of its own and counting its parent as foreign memory; a live grant the environment already names is kept, a dead one is replaced, a switched-off gate hands nothing on. The pure choice equals an independent Python model and an independent SQLite query over the language-agnostic fixture.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostCapacityInheritanceV1,hostInheritedGrantV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostGrantV1,type HostInheritableGrantV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import decisionFixture from "../../🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),child=fileURLToPath(new URL("./📜️child.ts",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,string|null>;})();
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const directory=mkdtempSync(join(tmpdir(),"hi-"));roots.push(directory);return directory;};
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(megabytes:number,label:string):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:megabytes,label});
const row=(id:string,pid:number,megabytes=1024,over:Partial<HostGrantV1>={}):HostGrantV1=>({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:1,observedMegabytes:null,pid,startMs:1,bootAtMs:1,checkout:"/",...over}) as HostGrantV1;

test("the cases reach a borrowed grant and no grant",()=>{
 expect(fixture.cases.some(item=>item.expect!==null)).toBe(true);
 expect(fixture.cases.some(item=>item.expect===null)).toBe(true);
});

for(const item of fixture.cases)test(`inherited grant: ${item.name}`,()=>{
 const got=hostInheritedGrantV1({ancestors:item.ancestors,ledger:item.ledger as unknown as HostInheritableGrantV1[]})??null;
 expect(got).toBe(item.expect);
 expect(expected[item.name]).toBe(item.expect);
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE ancestor(pid INTEGER, rank INTEGER)");db.run("CREATE TABLE grant_row(id TEXT, pid INTEGER, mb INTEGER, lent INTEGER, nested INTEGER, quiet INTEGER, foreign_row INTEGER)");
  item.ancestors.forEach((pid,rank)=>db.run("INSERT INTO ancestor VALUES (?,?)",[pid,rank]));
  for(const grant of item.ledger as Array<Record<string,unknown>>)db.run("INSERT INTO grant_row VALUES (?,?,?,?,?,?,?)",[grant.id as string,grant.pid as number,grant.reservedMegabytes as number,grant.lentSinceMs===undefined?0:1,grant.nestedIn===undefined?0:1,grant.quiet===true?1:0,grant.foreign===undefined?0:1]);
  const sql=db.query("SELECT g.id FROM grant_row g JOIN ancestor a ON a.pid=g.pid WHERE g.lent=0 AND g.nested=0 AND g.quiet=0 AND g.foreign_row=0 ORDER BY a.rank, g.mb DESC, g.id LIMIT 1").get() as {id:string}|null;
  expect(sql?.id??null).toBe(item.expect);
 }finally{db.close();}
});

const ports=(rows:readonly HostGrantV1[],ancestry:readonly number[]=[11,12])=>({directory:"/ledger",now:()=>1,ancestry:()=>ancestry,grants:()=>rows});
const environment=(over:Record<string,string|undefined>={})=>({SEMIO_HOST_CAPACITY_DIRECTORY:"/ledger",...over});

test("a missing grant variable names the grant of the nearest ancestor and carries the other capacity variables",()=>{
 const got=hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY_PRIORITY:"batch",PATH:"/bin"}),policy,ports([row("run00001",12,3219),row("cmd00001",11,1024)]));
 expect(got).toEqual({SEMIO_HOST_CAPACITY_DIRECTORY:"/ledger",SEMIO_HOST_CAPACITY_PRIORITY:"batch",SEMIO_HOST_CAPACITY_GRANT:"cmd00001",SEMIO_HOST_CAPACITY_PLAN:undefined});
});

test("a grant the environment names and that still lives is kept with its plan",()=>{
 const got=hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY_GRANT:"run00001",SEMIO_HOST_CAPACITY_PLAN:"{}"}),policy,ports([row("run00001",99,3219),row("cmd00001",11,1024)]));
 expect(got).toEqual({SEMIO_HOST_CAPACITY_DIRECTORY:"/ledger",SEMIO_HOST_CAPACITY_GRANT:"run00001",SEMIO_HOST_CAPACITY_PLAN:"{}"});
});

test("a grant the environment names and that is gone is replaced by the grant of an ancestor and its stale plan is dropped",()=>{
 const got=hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY_GRANT:"gone0001",SEMIO_HOST_CAPACITY_PLAN:"{}"}),policy,ports([row("run00001",12,3219)]));
 expect(got).toMatchObject({SEMIO_HOST_CAPACITY_GRANT:"run00001",SEMIO_HOST_CAPACITY_PLAN:undefined});
});

test("without a grant of any ancestor nothing is borrowed and the environment keeps asking the machine",()=>{
 expect(hostCapacityInheritanceV1(environment(),policy,ports([row("othe0001",99)]))).toEqual({SEMIO_HOST_CAPACITY_DIRECTORY:"/ledger"});
});

test("the one-shot variables of a handover, the phase marks and the requester are never handed on",()=>{
 const got=hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY_HANDOVER:"x",SEMIO_HOST_CAPACITY_PHASE_MARKS:"on",SEMIO_HOST_CAPACITY_REQUESTER:"{}"}),policy,ports([]));
 expect(Object.keys(got)).toEqual(["SEMIO_HOST_CAPACITY_DIRECTORY"]);
});

test("a gate that is switched off or disabled hands nothing on",()=>{
 expect(hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY:"off"}),policy,ports([row("run00001",12)]))).toEqual({});
 expect(hostCapacityInheritanceV1(environment(),{...policy,enabled:false},ports([row("run00001",12)]))).toEqual({});
});

test("a ledger that cannot be read leaves the carried variables untouched and never throws",()=>{
 const broken={...ports([]),grants:()=>{throw Error("busy");}};
 expect(hostCapacityInheritanceV1(environment({SEMIO_HOST_CAPACITY_GRANT:"run00001"}),policy,broken)).toEqual({SEMIO_HOST_CAPACITY_DIRECTORY:"/ledger",SEMIO_HOST_CAPACITY_GRANT:"run00001"});
});

test("a child process under a real grant of its parent finds that grant in the real ledger through its real ancestry",async()=>{
 const directory=fresh(),outer=request(2304,"outer");
 await withHostCapacityV1({directory,policy,request:outer,control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0})},async()=>{
  const spawned=Bun.spawn([process.execPath,child],{env:{PATH:process.env.PATH??"",HOME:process.env.HOME??"",SEMIO_HOST_CAPACITY_DIRECTORY:directory,INHERITANCE_TEST_POLICY:JSON.stringify({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,heartbeatMilliseconds:20,staleMilliseconds:60000}})},stdout:"pipe",stderr:"pipe"});
  const [text,error,status]=await Promise.all([new Response(spawned.stdout).text(),new Response(spawned.stderr).text(),spawned.exited]);
  expect(status,error).toBe(0);
  expect(JSON.parse(text)).toMatchObject({SEMIO_HOST_CAPACITY_GRANT:outer.id,SEMIO_HOST_CAPACITY_DIRECTORY:directory});
 });
},60000);
