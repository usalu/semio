import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🫀️holder.json";
import {holderAliveV1,holderOfLockV1,holderParsePsV1,holderPolicyV1,holderReadV1} from "../🫀️holder/🟨️.mjs";
import {holderAliveV1 as entryHolderAliveV1} from "../../../🥾️entry/🟨️.mjs";

const python=(program:string,input:unknown)=>{const run=spawnSync("python3",["-I","-c",program],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout);};
const ports=(row:typeof fixture.cases[number])=>({exists:()=>row.exists,read:()=>row.seen as never,ageMs:row.ageMs});

test("the policy is the one of the fixture",()=>{
 expect(holderPolicyV1.toleranceMilliseconds).toBe(fixture.toleranceMilliseconds);
 expect(holderPolicyV1.heartbeatStaleMilliseconds).toBe(fixture.heartbeatStaleMilliseconds);
});

test("a pid reused by Windows, a pid the table lost and a holder of another image are no live daemon (injected process table)",()=>{
 for(const row of fixture.cases){
  expect(holderAliveV1(row.record,ports(row)),row.name).toBe(row.expected);
  expect(entryHolderAliveV1(row.record as never,ports(row) as never),`${row.name} (boot program)`).toBe(row.expected);
 }
});

test("an independent Python oracle gives the same verdicts",()=>{
 const oracle=python(`import json,re,sys
rows=json.load(sys.stdin)
def alive(r):
    p=r["record"]["pid"]
    if not isinstance(p,int) or p<1 or not r["exists"]: return False
    s=r["seen"]
    if s=="gone": return False
    if s=="unknown": return r["ageMs"]<=60000
    if r["record"]["startMs"]: return abs(s["startMs"]-r["record"]["startMs"])<=3000
    return re.fullmatch(r"(bun|node|repo|deno)(\\.exe)?",s["image"],re.I) is not None
print(json.dumps([alive(r) for r in rows]))`,fixture.cases);
 expect(oracle).toEqual(fixture.cases.map(row=>row.expected));
});

test("the rows of ps are read to creation time and image",()=>{
 for(const row of fixture.psRows)expect(holderParsePsV1(row.text),row.text).toEqual(row.expected);
 const own=holderReadV1(process.pid);
 expect(typeof own==="object"&&own.startMs>0).toBe(true);
 expect(holderReadV1(99998)).toBe("gone");
});

test("this very process is alive by identity, a lock naming another start of the same pid is not",()=>{
 const own=holderReadV1(process.pid) as {startMs:number};
 expect(holderAliveV1({pid:process.pid,startMs:own.startMs})).toBe(true);
 expect(holderAliveV1({pid:process.pid,startMs:own.startMs-3_600_000})).toBe(false);
});

test("the lock of a worktree is read without trust in the bare pid, and an old lock of an unreadable table is no daemon",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-holder-")),file=join(directory,"daemon.lock");
 try{
  expect(holderOfLockV1(file).state).toBe("absent");
  writeFileSync(file,JSON.stringify({version:1,pid:23432,startMs:1766000000000}));
  expect(holderOfLockV1(file,{exists:()=>true,read:()=>({startMs:1766003600000,image:"bun.exe"})})).toMatchObject({state:"record",pid:23432,alive:false});
  expect(holderOfLockV1(file,{exists:()=>true,read:()=>({startMs:1766000000100,image:"bun.exe"})})).toMatchObject({alive:true});
  const old=new Date(Date.now()-600_000);utimesSync(file,old,old);
  expect(holderOfLockV1(file,{exists:()=>true,read:()=>"unknown"})).toMatchObject({alive:false});
  writeFileSync(file,"{}");
  expect(holderOfLockV1(file).state).toBe("invalid");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
