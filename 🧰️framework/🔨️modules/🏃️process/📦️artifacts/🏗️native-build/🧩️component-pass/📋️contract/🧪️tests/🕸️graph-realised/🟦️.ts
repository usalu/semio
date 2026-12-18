import{test,expect}from"bun:test";
import Ajv from"ajv";
import schema from"../../../🧬️schema/🔣️.json";
import corpus from"./🔣️.json";
import{graphRealisedPipelineV1}from"../../🟦️.ts";

/** 🪡️ A pipeline whose jobs name graph tasks is reduced to the jobs the driver still runs: the language-neutral corpus, the closed schema checked by Ajv, and the independent Python model (`🐍️.py`) agree. */
test("graph-realised pipeline drops exactly the jobs a graph task realises",()=>{
 const ajv=new Ajv({strict:false});ajv.compile(schema);const pipelineSchema=ajv.compile({$ref:schema.$id+"#/definitions/PipelineV1"});
 for(const row of corpus.cases){
  let output:unknown,refused=false;try{output=graphRealisedPipelineV1(row.pipeline as never);}catch{refused=true;}
  expect(refused,row.name).toBe(row.refused);
  if(refused){expect(pipelineSchema(row.pipeline),row.name).toBe((row as {schemaValid?:boolean}).schemaValid);continue;}
  expect(output,row.name).toEqual(row.expected);expect(pipelineSchema(output),row.name).toBe(true);
 }
});
