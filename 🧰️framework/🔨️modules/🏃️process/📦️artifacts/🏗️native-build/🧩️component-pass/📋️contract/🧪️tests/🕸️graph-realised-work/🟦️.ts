import{test,expect}from"bun:test";
import corpus from"./🔣️.json";
import{graphRealisedWorkV1}from"../../🟦️.ts";

/** 🧮️ The work a driver keeps once passes and jobs are graph tasks: the language-neutral corpus is checked here and by the independent Python model (`🐍️.py`). */
test("graph-realised work subtracts the pass components and reports an idle driver",()=>{
 for(const row of corpus.cases){
  let output:ReturnType<typeof graphRealisedWorkV1>|undefined;
  try{output=graphRealisedWorkV1(row.pipeline as never,row.components===null?undefined:new Set(row.components));}catch{output=undefined;}
  if(row.expected===null){expect(output,row.name).toBeUndefined();continue;}
  expect(output,row.name).toBeDefined();
  expect(output!.components===undefined?null:[...output!.components].sort(),row.name).toEqual(row.expected.components);
  expect(output!.pipeline.jobs.length,row.name).toBe(row.expected.openJobs);
  expect(output!.pipeline.passes,row.name).toBeUndefined();
  expect(output!.idle,row.name).toBe(row.expected.idle);
 }
});
