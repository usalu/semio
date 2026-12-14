import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {requireComponentSourceV1,requireComponentSourcePlanV1,requireComponentSourceDeclarationV1} from "../🟦️.ts";
import fixture from "./factory-authority.json" with {type:"json"};
test("factory authority is exclusive and refuses forged claims",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["prepared","root","factory","verdict"],additionalProperties:false,properties:{prepared:{type:"boolean"},root:{type:"boolean"},factory:{type:"boolean"},verdict:{enum:["live","forged","exclusive"]}}}}}},db=new Database(":memory:");
 try{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const count=Number(row.prepared)+Number(row.root)+Number(row.factory),oracle=(db.query("select case when ?1>1 then 'exclusive' when ?1=1 then 'forged' else 'live' end verdict").get(count) as {verdict:string}).verdict;expect(oracle).toBe(row.verdict);const input={...row.prepared?{preparedCut:{}}:{},...row.root?{retainedClaim:{}}:{},...row.factory?{retainedFactoryClaim:{}}:{}} as never,invocation={} as never,control={} as never;for(const run of [()=>requireComponentSourceV1(input,invocation,control),()=>requireComponentSourcePlanV1(input,invocation,control,new Set(["pdf"])),()=>requireComponentSourceDeclarationV1(input,invocation,control,"/a","a")]){if(oracle==="live")expect(run()).toBeUndefined();else expect(run).toThrow(oracle==="exclusive"?"One component source authority required":"Live retained factory claim required");}}}finally{db.close();}
});
