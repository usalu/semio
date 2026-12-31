import referenceCases from "./📬️reference.json";
import dependencyCases from "./🔗️dependencies.json";
import publicationCases from "./flow-publication.json";
import callerSchema from "../../../🧬️schema/📥️caller.json";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {isSelectedFlowPrerequisiteV1,requireBuildFlowTaskSourceV1,flowPrerequisiteOutcomeV1,recordFlowTaskGenerationV1,withFlowGenerationOutcomeV1,withBuildFlowTaskSourceV1} from "../🟦️.ts";
test("only the exact release Flow task selected by the site graph is admitted",()=>{
 const valid=new Ajv({strict:false}).compile(schema),db=new Database(":memory:"),oracle=db.query("select ?1 and ?2 and ?3 as ok"),site="@semio-tech/framework-os-dev:build-local-site-shooting-react-release",flow="semio-framework-os-flow-browser-package:wasm:release";
 try{for(const row of cases){const tasks:any={};if(row.selected)tasks[site+":release"]={id:site+":release",project:"@semio-tech/framework-os-dev",target:"build-local-site-shooting-react-release",configuration:"release",dependencies:row.dependency?[flow]:[]};tasks[flow]={id:flow,...row.task,dependencies:[]};const expected=(oracle.get(Number(valid(row.task)),Number(row.selected),Number(row.dependency)) as {ok:number}).ok===1;expect(expected).toBe(row.expected);expect(isSelectedFlowPrerequisiteV1(site,row.task,{tasks})).toBe(expected);}}
 finally{db.close();}
});

test("Flow task capability binds its output and publication receipt",()=>{
 const validate=new Ajv({strict:false}).compile(callerSchema.properties.flowTask);
 const value={version:1,producer:"semio-framework-os-flow-browser-package:wasm:release",path:"/products/flow",owner:"fixture",receipt:{device:"1",inode:"2"}};
 for(const {publication,accepted} of publicationCases)expect(validate({...value,publication})).toBe(accepted);
 expect(validate(value)).toBe(false);
 expect(validate({...value,publication:publicationCases[0]!.publication,receipt:{device:"x",inode:"2"}})).toBe(false);
 expect(validate({...value,publication:publicationCases[0]!.publication,receipt:{device:"1"}})).toBe(false);
 const publication=publicationCases[0]!.publication;
 expect(validate({...value,publication,producer:"other:wasm:release"})).toBe(false);
 expect(validate({...value,publication,other:true})).toBe(false);
});

test("a fabricated held Flow task source is never authority",async()=>{
 expect(()=>requireBuildFlowTaskSourceV1({} as any,{} as any,{} as any)).toThrow();
 await expect(recordFlowTaskGenerationV1({} as any,{} as any,{},{})).rejects.toThrow("Live Flow task graph custody required");
 await expect(withFlowGenerationOutcomeV1({} as any,{} as any,{},"graph",async()=>undefined)).rejects.toThrow("Issued Flow generation outcome required");
 await expect(withBuildFlowTaskSourceV1({} as any,{} as any,async()=>undefined)).rejects.toThrow();
});

test("site Original admits only a bounded Flow prerequisite reference",()=>{const validate=new Ajv({strict:false}).compile(callerSchema.properties.flowPrerequisite);for(const row of referenceCases)expect(validate(row.value)).toBe(row.expected);});

test("scheduler forwards only one direct Flow outcome",()=>{const db=new Database(":memory:"),count=db.query("select count(*) as n from json_each(?1) where json_extract(value,'$.task') = ?2");try{for(const row of dependencyCases){const entries=row.tasks.map((task,index)=>({task,outcome:{index}})),matches=(count.get(JSON.stringify(entries),"semio-framework-os-flow-browser-package:wasm:release") as {n:number}).n;if(matches>1)expect(()=>flowPrerequisiteOutcomeV1(entries)).toThrow();else expect(flowPrerequisiteOutcomeV1(entries)).toBe(matches?entries.find(x=>x.task==="semio-framework-os-flow-browser-package:wasm:release")!.outcome:undefined);}}finally{db.close()}});

test("Flow outcome accepts mixed scheduler rows without weakening identity",()=>{
 const flow="semio-framework-os-flow-browser-package:wasm:release",db=new Database(":memory:"),oracle=db.query("select json_extract(value,'$.outcome.token') as token from json_each(?1) where json_extract(value,'$.task')=?2");
 try{
  const rows:ReadonlyArray<{task:string;outcome?:{token:string};staticOutcome?:{token:string}}>=[{task:"static:build:release",staticOutcome:{token:"static"}},{task:flow,outcome:{token:"flow"}}];
  const expected=oracle.get(JSON.stringify(rows),flow) as {token:string};
  expect(flowPrerequisiteOutcomeV1(rows)?.token).toBe(expected.token);
  expect(flowPrerequisiteOutcomeV1([{task:"static:build:release"}])).toBeUndefined();
  expect(flowPrerequisiteOutcomeV1([{task:flow}])).toBeUndefined();
  expect(()=>flowPrerequisiteOutcomeV1([...rows,{task:flow}])).toThrow("Exactly one direct Flow prerequisite outcome required");
 }finally{db.close();}
});
