/** ⏱️ Law: a remote run never costs more than its grace beyond a local run. The grace is a pure table (`cases.json`, checked against SQLite and lodash); a file whose remote run has not finished within it runs here too, the first of both to finish wins and the other is cancelled. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import clamp from "lodash/clamp";
import schema from "./cases.schema.json" with {type:"json"};
import cases from "./cases.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import type {TestFileResultV1,TestFileRouteV1} from "../../🟦️.ts";
import {runTestFileRoutesV1} from "../../🏃️run/🟦️.ts";
import type {TestFileRemoteV1} from "../../🌐️remote/🟦️.ts";
import {testFileRemoteGraceMsV1,testFileSettleWithinV1} from "../../🌐️remote/⏳️grace/🟦️.ts";

const own="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts";
const root=(()=>{let directory=import.meta.dir;while(!Bun.file(directory+"/MODULE.bazel").size&&directory!=="/")directory=directory.slice(0,directory.lastIndexOf("/"))||"/";return directory;})();
const route:TestFileRouteV1={file:own,mode:"plain",runner:"bun-test",environment:"node",table:null,suite:"plain",owner:"test-file",typecheck:"none",budgetMs:60000,python:false,launcher:null,runsOnHost:true};
const passed=(file:string):TestFileResultV1=>({version:1,status:"passed",seconds:0.2,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",status:"passed",seconds:0.2,pass:1,fail:0}]});
const pause=(milliseconds:number,signal:AbortSignal):Promise<boolean>=>new Promise(resolve=>{if(signal.aborted){resolve(false);return;}const timer=setTimeout(()=>{signal.removeEventListener("abort",stop);resolve(true);},milliseconds),stop=():void=>{clearTimeout(timer);resolve(false);};signal.addEventListener("abort",stop,{once:true});});

test("the cases follow their schema",()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
});

test("the grace table is the same in the policy, in SQLite and in lodash",()=>{
 expect(policy.remoteGrace).toEqual(cases.rule);
 const db=new Database(":memory:");
 try{for(const row of cases.grace){
  const rule=cases.rule,unknown=row.expectedMs===null||row.expectedMs<=0,expected=unknown?rule.unknownExpectedMs:row.expectedMs!;
  const sql=db.query("SELECT MIN(?4, MAX(?3, CAST(ROUND(?1 + ?2 * ?5 / 10000.0) AS INTEGER))) AS grace").get(rule.baseMs,expected,rule.floorMs,rule.ceilingMs,rule.factorBasisPoints) as {grace:number};
  const library=clamp(Math.round(rule.baseMs+expected*rule.factorBasisPoints/10000),rule.floorMs,rule.ceilingMs);
  expect(testFileRemoteGraceMsV1(row.expectedMs??undefined,rule),row.id).toBe(row.graceMs);
  expect(sql.grace,row.id).toBe(row.graceMs);
  expect(library,row.id).toBe(row.graceMs);
 }}finally{db.close();}
});

test("a bounded wait reports the value, a pending answer or the rejection, and leaves no timer behind",async()=>{
 expect(await testFileSettleWithinV1(Promise.resolve(7),1000)).toEqual({pending:false,value:7});
 expect(await testFileSettleWithinV1(new Promise<number>(()=>{}),20)).toEqual({pending:true});
 await expect(testFileSettleWithinV1(Promise.reject(Error("lost")),1000)).rejects.toThrow("lost");
});

for(const row of cases.race)test(`race: ${row.id}`,async()=>{
 const db=new Database(":memory:");
 let oracle:string;
 try{
  oracle=(db.query("SELECT CASE WHEN ?1 = 'ran' AND ?2 <= ?3 THEN 'remote-before-grace' WHEN ?1 = 'ran' AND ?2 < ?3 + ?4 THEN 'remote-after-grace' ELSE 'local' END AS winner").get(row.remote.kind,row.remote.afterMs??1e9,row.graceMs,row.localMs) as {winner:string}).winner;
 }finally{db.close();}
 expect(oracle).toBe(row.winner);
 const seen={localStarted:false,localAborted:false,remoteAborted:false},notices:string[]=[];
 const remote:TestFileRemoteV1=async(file,_budget,call)=>{
  const finished=await pause(row.remote.afterMs??1e9,call.signal!);
  seen.remoteAborted=call.signal!.aborted;
  if(!finished)return{kind:"cancelled"};
  return row.remote.kind==="ran"?{kind:"ran",origin:"g1-m06",seconds:0.1,output:"",result:passed(file)}:{kind:"local",reason:"queue-timeout",detail:"",attempted:true};
 };
 const capacity=(async(_suite:string,_environment:unknown,_body:unknown,_cargo:unknown,options?:{signal?:AbortSignal})=>{
  seen.localStarted=true;
  const signal=options?.signal??new AbortController().signal,finished=await pause(row.localMs,signal);
  if(!finished){seen.localAborted=true;throw signal.reason;}
 }) as never;
 const rules={...policy,remoteGrace:{unknownExpectedMs:row.graceMs,baseMs:0,factorBasisPoints:10000,floorMs:1,ceilingMs:3600000}};
 const began=performance.now();
 const result=await runTestFileRoutesV1(root,[route],{bail:false,json:true,language:"en"},{remote:Object.assign(remote,{}),notice:line=>{notices.push(line);},tables:new Map(),policy:rules as never,capacity,capacityWaitMs:null,ensureWarden:()=>{}});
 const elapsed=performance.now()-began;
 expect(result.files).toHaveLength(1);
 expect(result.status).toBe("passed");
 if(row.winner==="local"){
  expect(result.files[0]!.ranOn).toBeUndefined();
  expect(seen.localAborted).toBe(false);
  expect(elapsed).toBeLessThan(row.graceMs+row.localMs+2000);
 }else{
  expect(result.files[0]!.ranOn).toBe("g1-m06");
  expect(seen.localAborted).toBe(row.winner==="remote-after-grace");
  expect(seen.localStarted).toBe(row.winner==="remote-after-grace");
 }
 if(row.remote.kind==="hang"||(row.remote.kind==="ran"&&row.winner==="local"))expect(seen.remoteAborted).toBe(true);
 expect(notices.some(line=>line.includes("did not finish on another machine"))).toBe(row.winner!=="remote-before-grace"&&!(row.winner==="local"&&row.remote.kind==="local"&&(row.remote.afterMs??0)<row.graceMs));
});
