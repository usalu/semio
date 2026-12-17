import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./child-output.json" with {type:"json"};
import {createChildOutputProgressV1} from "../🟦️.ts";

test("child output counts real lines but excludes split heartbeats",()=>{
 using db=new Database(":memory:");
 for(const row of cases){let count=0;const tracker=createChildOutputProgressV1(()=>count++);for(const chunk of row.chunks)tracker.push(chunk);tracker.end();const oracle=db.query("with recursive lines(line,rest) as (select '',?1||char(10) union all select substr(rest,1,instr(rest,char(10))-1),substr(rest,instr(rest,char(10))+1) from lines where rest<>'') select count(*) as count from lines where line<>'' and line not glob '[[]repo] still working after *' and line not glob '[[]*] still running after *'").get(row.chunks.join(''));expect({count},row.name).toEqual(oracle);expect(count).toBe(row.progress);}
});

import {createVirtualScriptProcessClockV1} from "./🕰️virtual/🟦️.ts";
import {startScriptProcessWatchdogV1,useScriptProcessClockV1} from "../🟦️.ts";

test("real child output prevents a defunct-shortcut stop and silence still stops",async()=>{
 const clock=createVirtualScriptProcessClockV1(),restore=useScriptProcessClockV1(clock),previous=process.env.SEMIO_SCRIPT_DEFUNCT_IDLE_MS;process.env.SEMIO_SCRIPT_DEFUNCT_IDLE_MS="1000";
 let stopped=0,pid=10;const tracker=createChildOutputProgressV1(),stop=startScriptProcessWatchdogV1({children:()=>[pid,11],cpu:()=>20,defunct:()=>1,stallMilliseconds:100,idleTreeMilliseconds:3000,checkMilliseconds:10,onStall:()=>stopped++});
 try{for(let i=0;i<20;i++){pid++;tracker.push("Compiling unit\n");await clock.advance(80);}expect(stopped).toBe(0);tracker.push("[repo] still working after 12 s\n");await clock.advance(1200);expect(stopped).toBe(1);}finally{stop();restore();if(previous===undefined)delete process.env.SEMIO_SCRIPT_DEFUNCT_IDLE_MS;else process.env.SEMIO_SCRIPT_DEFUNCT_IDLE_MS=previous;}
});
