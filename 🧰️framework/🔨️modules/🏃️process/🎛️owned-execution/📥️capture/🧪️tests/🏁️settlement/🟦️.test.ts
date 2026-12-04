import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {EventEmitter} from "node:events";
import {PassThrough} from "node:stream";
import vectors from "./🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {ownedCaptureIncompleteV1} from "../../🩺️settlement/🟦️.ts";
import {settleOwnedChildV1} from "../../../🏁️settlement/🟦️.ts";

test("only forced stream settlement refuses an otherwise complete capture",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true,allowUnionTypes:true}).compile(schema.definitions.IncompleteOutput);
 try{for(const row of vectors){
  const failure=ownedCaptureIncompleteV1(row as never,"program"),oracle=db.query<{incomplete:number},[string]>("select ? = 'force' incomplete").get(row.kind)!;
  expect(failure!==undefined).toBe(row.incomplete);expect(failure!==undefined).toBe(oracle.incomplete===1);
  if(failure){expect(validate(failure.cause)).toBe(true);expect(failure.cause).toEqual({version:1,kind:"output-incomplete",program:"program",programTruncated:false,status:row.code,signal:row.signal});}
 }}finally{db.close();}
});

test("an observed exit without stream close refuses while a completed stream succeeds",async()=>{
 for(const complete of [false,true]){
  const child=Object.assign(new EventEmitter(),{pid:12345,stdin:new PassThrough(),stdout:new PassThrough(),stderr:new PassThrough()}),result=settleOwnedChildV1(child as never,"controlled",{graceMilliseconds:30,livenessMilliseconds:5,present:()=>false});
  child.emit("exit",0,null);if(complete)child.emit("close",0,null);
  const settled=await result;expect(settled.kind).toBe(complete?"closed":"force");expect(ownedCaptureIncompleteV1(settled,"controlled")===undefined).toBe(complete);
  for(const stream of [child.stdin,child.stdout,child.stderr])stream.destroy();
 }
});
