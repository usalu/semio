import assert from "node:assert/strict";
import {test} from "bun:test";
import {r2OpeningCutLine,requireR2OpeningCut} from "./release-r2-cut";

test("the reconciled descriptor follows all three supervised producers",()=>{
 const [o12Run,coreRun,producerRun,descriptor]=[1,2,3,4].map(n=>"20261229T190000000Z-"+n+"-abcdef") as [string,string,string,string];
 const start=(id:string)=>"Run "+id+": output and log are kept on this machine in /fixture";
 const end=(id:string)=>"Run "+id+" ended with exit code 0: output and log in /fixture";
 const link={o12Run,coreRun,producerRun},line=r2OpeningCutLine(link);
 const events=[start(o12Run),end(o12Run),start(coreRun),end(coreRun),start(producerRun),end(producerRun),line,start(descriptor),end(descriptor)];
 assert.deepEqual(requireR2OpeningCut(events.join("\n"),descriptor),link);
 for(const bad of [
  events.filter(row=>row!==end(coreRun)),
  [...events,line],
  events.toReversed(),
  [start(descriptor),...events.slice(0,7),end(descriptor)],
  [...events.slice(0,4),start(producerRun),start(producerRun),...events.slice(5)],
 ])assert.throws(()=>requireR2OpeningCut(bad.join("\n"),descriptor));
 assert.throws(()=>requireR2OpeningCut(events.join("\n"),o12Run));
});
