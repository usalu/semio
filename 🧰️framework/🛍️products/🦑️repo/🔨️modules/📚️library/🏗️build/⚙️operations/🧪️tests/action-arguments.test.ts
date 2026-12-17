import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import semioSchema from "../../🔧️tools/🐙️semio/🧬️schema/🔣️.json" with {type:"json"};
import rows from "./action-arguments.json" with {type:"json"};
import {parseBuildCacheArgumentsV1,runBuildCacheOperationV1} from "../🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("cache action arguments follow the neutral vectors and SQLite JSON oracle",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile({$schema:semioSchema.$schema,definitions:semioSchema.definitions,$ref:"#/definitions/ActionReceiptRequest"});
 try{
  for(const row of rows){
   if(row.action){
    const parsed=parseBuildCacheArgumentsV1(row.tool,row.args);
    expect(parsed.action).toEqual(row.action);
    expect(validate(parsed.action)).toBe(true);
    const valid=db.query("select length(json_extract(?, '$.key')) = 64 and json_extract(?, '$.key') not glob '*[^0-9a-f]*' and length(json_extract(?, '$.task')) > 0").get(...Array(3).fill(JSON.stringify(parsed.action))) as Record<string,number>;
    expect(Object.values(valid)[0]).toBe(1);
   }else expect(()=>parseBuildCacheArgumentsV1(row.tool,row.args)).toThrow();
  }
 }finally{db.close();}
});

test("the managed status receives the parsed task and key",async()=>{
 const row=rows[0]!,action=row.action!;
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"action-arguments",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
  const context={root:".",invocation,phaseControl:createIssuedResourceControlV1(invocation,"test:action-arguments",0)};
  const result=await runBuildCacheOperationV1("semio",row.args,context,async()=>({
   tool:"semio",
   status:async received=>{expect(received.action).toEqual(action);return {version:1,tool:"semio",...action,status:"matched"};},
   clear:async()=>{throw Error("unexpected clear");},
  }));
  expect(result).toEqual({version:1,tool:"semio",...action,status:"matched"});
  const injected={...context,action};
  const aggregate=await runBuildCacheOperationV1("semio",["status","--tasks"],injected,async()=>({
   tool:"semio",
   status:async received=>{expect(received.action).toBeUndefined();return {version:1,tool:"semio",available:true,directory:null,entries:0,bytes:0};},
   clear:async()=>{},
  }));
  expect(aggregate).toEqual({version:1,tool:"semio",available:true,directory:null,entries:0,bytes:0});
 });
});
