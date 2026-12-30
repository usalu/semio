/** ⚖️ Contract: one report that is read too slowly never costs a machine whose own record proves its heads, a complete judgement is shared by all processes and never counts longer than declared, and with nothing in hand nobody is trusted.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {headJudgementV1,readHeadJudgementV1,unprovenHeadsV1,type HeadRecordV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const root=mkdtempSync(join(tmpdir(),"judgement-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));
let count=0;
const file=()=>join(root,`j${count++}`,"ready-divergence.json"),names=(set:ReadonlySet<string>|undefined)=>set===undefined?undefined:[...set].sort();

test("the machines without proof equal the Python model on every vector",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(vectors.cases.map(row=>row.unproven));
 for(const row of vectors.cases){
  const records=new Map(Object.entries(row.records as Record<string,HeadRecordV1|null>).map(([origin,record])=>[origin,record??undefined] as const)),found=unprovenHeadsV1(records,row.authorities,vectors.nowMs,vectors.recentMilliseconds);
  expect(found===undefined?null:[...found],row.name).toEqual(row.unproven);
 }
});

test("a complete judgement is written once and serves the next process while it is fresh, without a second reading",async()=>{
 const path=file();let clock=1_000_000,asked=0;
 const input={file:path,store:"/store",now:()=>clock,freshMilliseconds:20_000,staleMilliseconds:120_000,full:async()=>{asked++;return new Set(["b"]);},unproven:async()=>new Set(["x"])};
 expect(names(await headJudgementV1(input))).toEqual(["b"]);
 clock+=19_999;expect(names(await headJudgementV1(input))).toEqual(["b"]);expect(asked).toBe(1);
 clock+=1;await headJudgementV1(input);expect(asked).toBe(2);
 expect(existsSync(path)).toBe(true);
});

test("a report that does not come leaves the recorded judgement in force until its age, then only the machines without proof are left out, and with nothing nobody is trusted",async()=>{
 const path=file();let clock=1_000_000;
 const base={file:path,store:"/store",now:()=>clock,freshMilliseconds:20_000,staleMilliseconds:120_000};
 await headJudgementV1({...base,full:async()=>new Set(["b"]),unproven:async()=>undefined});
 const slow={...base,full:async()=>undefined,unproven:async()=>new Set(["c","d"])};
 clock+=119_999;expect(names(await headJudgementV1(slow))).toEqual(["b"]);
 clock+=1;expect(names(await headJudgementV1(slow))).toEqual(["c","d"]);
 expect(names(await headJudgementV1({...slow,unproven:async()=>undefined}))).toBeUndefined();
 expect(names(await headJudgementV1({...slow,full:async()=>{throw Error("unreadable");},unproven:async()=>{throw Error("unreadable");}}))).toBeUndefined();
 expect(readHeadJudgementV1(path,"/store",1_000_000+5,120_000)?.takenMs,"a slow report never renews the record").toBe(1_000_000);
});

test("a record of another store, from the future or torn is none",()=>{
 const path=join(root,"plain.json");
 writeFileSync(path,JSON.stringify({version:1,store:"/store",takenMs:1000,origins:["b"]}));
 expect(readHeadJudgementV1(path,"/store",2000,5000)?.origins.has("b")).toBe(true);
 expect(readHeadJudgementV1(path,"/other",2000,5000)).toBeUndefined();
 expect(readHeadJudgementV1(path,"/store",999,5000)).toBeUndefined();
 writeFileSync(path,readFileSync(path,"utf8").slice(0,30));
 expect(readHeadJudgementV1(path,"/store",2000,5000)).toBeUndefined();
});
