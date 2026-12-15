import {expect,test} from "bun:test";
import {parseCpuTimeV1,probeSliceWorkerV1,workerNoticeOfStateV1,workerStateV1,workerTreeOfTableV1} from "../../🏛️service/🌐️host/🩺️worker-state/🟨️.mjs";
import {renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import vectors from "./🔣️.json";

test("the CPU column of ps is read to milliseconds, and nothing else is read",()=>{
 for(const row of vectors.cpuTimes)expect(parseCpuTimeV1(row.text),row.text).toBe(row.milliseconds??undefined);
});

test("the CPU time and liveness of the worker come from its process tree",()=>{
 for(const row of vectors.trees)expect(workerTreeOfTableV1(row.table,row.root),row.name).toEqual(row.expected);
 expect(probeSliceWorkerV1("not json",()=>"")).toBeUndefined();
 expect(probeSliceWorkerV1({pid:7,phase:{name:"owners"}},()=>vectors.trees[0]!.table.replaceAll("100","7"))).toMatchObject({pid:7,phase:"owners",alive:true});
 expect(probeSliceWorkerV1({pid:7,phase:{name:"owners"}},()=>undefined)).toEqual({pid:7,phase:"owners"});
});

test("waiting, computing, hanging, dead and unknown are told apart from the facts alone",()=>{
 for(const row of vectors.states){
  let clock:any,last:any;
  for(const step of row.steps){last=workerStateV1({reservation:step.reservation as never,facts:(step as {facts?:unknown}).facts as never,clock,nowMs:step.at,hangMilliseconds:vectors.hangMilliseconds});clock=last.clock;}
  expect(last.state,row.name).toBe(row.expected);
 }
});

test("every state tells its facts in both languages and never leaves a placeholder open",()=>{
 for(const row of vectors.states){
  let clock:any,last:any;
  for(const step of row.steps){last=workerStateV1({reservation:step.reservation as never,facts:(step as {facts?:unknown}).facts as never,clock,nowMs:step.at,hangMilliseconds:vectors.hangMilliseconds});clock=last.clock;}
  const notice=workerNoticeOfStateV1(last,41),text=renderBothV1("host-slice-owners-"+notice.key,{seconds:41,limit:notice.limit,owners:"",used:0,budget:0,kind:"",minimum:0,floor:0,cause:"",pid:notice.pid,phase:notice.phase,cpu:notice.cpu,still:notice.still}) as {en:string;de:string};
  expect(text.en,row.name).not.toContain("{");expect(text.de,row.name).not.toContain("{");
  for(const word of row.en)expect(text.en,row.name).toContain(word);
  for(const word of row.de)expect(text.de,row.name).toContain(word);
 }
});
