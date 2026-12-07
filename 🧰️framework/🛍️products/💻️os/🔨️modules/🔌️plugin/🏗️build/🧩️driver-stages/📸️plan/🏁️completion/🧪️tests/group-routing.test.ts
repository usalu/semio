import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./group-routing.json" with {type:"json"};
import {preparedBrowserCompletionEnabledV1} from "../🟦️.ts";
test("grouped Sourcing selects per-component completion issuance",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["variant","passes","packages","jobs","dependencies","enabled"],properties:{variant:{type:"string"},passes:{type:"integer"},packages:{type:"integer"},jobs:{type:"integer"},dependencies:{type:"integer"},enabled:{type:"boolean"}}}}}},db=new Database(":memory:");
 try{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const oracle=Boolean(db.query("select ?1 = \"sourcing\" or (?2=1 and ?3=1 and ?4=0 and ?5=0)").values(row.variant,row.passes,row.packages,row.jobs,row.dependencies)[0]![0]);expect(oracle).toBe(row.enabled);expect(preparedBrowserCompletionEnabledV1(row.variant,row.passes,row.packages,row.jobs,row.dependencies)).toBe(oracle);}}finally{db.close();}
});
