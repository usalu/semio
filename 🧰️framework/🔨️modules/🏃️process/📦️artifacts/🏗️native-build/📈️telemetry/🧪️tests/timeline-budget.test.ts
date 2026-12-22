import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import fixture from "./🧫️fixtures/timeline-budget.json" with {type:"json"};
import {createTimelineAppenderV1,startTimelineV1} from "../🟦️.ts";
import {declareBuildTestEnvelopeV1,registerBuildTestLawV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../🏗️build/🎟️capacity/🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:timeline-budget",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});

test("timeline accepts only a bounded prefix measured in UTF-8 bytes",()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"timeline-budget-")),path=join(root,"timeline.jsonl"),db=new Database(":memory:");
 try{
  db.run("create table lines (ordinal integer, line text)");fixture.lines.forEach((line,i)=>db.run("insert into lines values (?,?)",[i,line]));
  const expected=db.query("select sum(length(cast(line as blob))) over (order by ordinal) <= ? as accepted from lines order by ordinal").all(fixture.maximumBytes).map((row:any)=>Boolean(row.accepted));
  expect(()=>createTimelineAppenderV1(path,undefined,33554433)).toThrow();
  const append=createTimelineAppenderV1(path,undefined,fixture.maximumBytes),actual=fixture.lines.map(append);
  expect(expected).toEqual(fixture.accepted);expect(actual).toEqual(expected);
  expect(readFileSync(path,"utf8")).toBe(fixture.lines.filter((_line,i)=>expected[i]).join(""));
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

registerBuildTestLawV1("timeline budget preserves live monitoring and clean cancellation","sdk-fence",async original=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"timeline-live-"));
 try{
  const control=scriptCompilerAdmissionControlV1(original,"telemetry:bounded",0),path=join(root,"timeline.jsonl");let samples=0;
  const sampler=startTimelineV1({control,path,intervalMs:50,maximumBytes:0,counters:()=>({rustcRunning:0,admissionWaiting:0,rustcRssBytes:0,frozen:false,tokensHeld:0,stagesRunning:0,stagesWaiting:0}),onRow:async()=>{samples++;}});
  await Bun.sleep(300);const rows=await sampler.stop();expect(samples).toBeGreaterThan(0);expect(rows).toEqual([]);const stopped=samples;await Bun.sleep(100);expect(samples).toBe(stopped);
 }finally{rmSync(root,{recursive:true,force:true});}
});
