import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./completion-roster.json" with {type:"json"};
import {requireCompletionRosterV1,withPreparedBrowserCompletionsV1,withPreparedBrowserCompletionMemberV1} from "../👓️reading/🟦️.ts";
test("completion roster matches the selected cut and profile exactly",()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["mutation","accepted"],properties:{mutation:{enum:["none","missing","duplicate","digest","profile","extra"]},accepted:{type:"boolean"}}}}}},db=new Database(":memory:"),ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],digest="a".repeat(64);
 try{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const records=ids.map(plugin=>({plugin,sourceCutDigest:digest,profile:"prototype"}));if(row.mutation==="missing")records.pop();if(row.mutation==="duplicate")records[3]={...records[0]!};if(row.mutation==="digest")records[1]!.sourceCutDigest="b".repeat(64);if(row.mutation==="profile")records[1]!.profile="release";if(row.mutation==="extra")records.push({plugin:"extra",sourceCutDigest:digest,profile:"prototype"});const sql="select json_array_length(?1)=json_array_length(?2) and not exists (select value from json_each(?2) i where (select count(*) from json_each(?1) r where json_extract(r.value,\"$.plugin\")=i.value and json_extract(r.value,\"$.sourceCutDigest\")=?3 and json_extract(r.value,\"$.profile\")=\"prototype\") != 1)",oracle=Boolean(db.query(sql).values(JSON.stringify(records),JSON.stringify(ids),digest)[0]![0]);expect(oracle).toBe(row.accepted);if(oracle)expect(()=>requireCompletionRosterV1(ids,records,digest,"prototype")).not.toThrow();else expect(()=>requireCompletionRosterV1(ids,records,digest,"prototype")).toThrow();}}finally{db.close();}
});


test("forged groups and proof cannot borrow completion artifacts",async()=>{
 await expect(withPreparedBrowserCompletionMemberV1({} as never,{} as never,"sourcing",async()=>undefined)).rejects.toThrow("Live prepared completion group required");
 await expect(withPreparedBrowserCompletionsV1("/workspace",{} as never,{} as never,{} as never,[],async()=>undefined)).rejects.toThrow("Live prepared component cut required");
});
