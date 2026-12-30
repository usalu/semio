import assert from "node:assert/strict";
import {test} from "bun:test";
import {requireJackRegistryWarmV1} from "./recover-jack-lz-lock";

test("the canonical lock follows the exact successful online Cargo stage",()=>{
 const progress="[stage] online workspace update",result="stage cargo passed in 1.2 s",log=progress+"\n"+result+"\n";
 const online={startedAtMs:21,finishedAtMs:30};
 const failed={finishedAtMs:20};
 assert.doesNotThrow(()=>requireJackRegistryWarmV1(online,failed,log,progress,result));
 for(const [record,transcript] of [
  [{...online,startedAtMs:19},log],
  [online,result+"\n"+progress],
  [online,log+progress],
  [online,log+result],
  [online,result],
  [online,progress],
 ] as const)assert.throws(()=>requireJackRegistryWarmV1(record,failed,transcript,progress,result));
});
