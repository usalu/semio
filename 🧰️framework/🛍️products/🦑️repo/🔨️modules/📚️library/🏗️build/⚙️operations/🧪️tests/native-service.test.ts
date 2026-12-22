import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import catalog from "../🔣️catalog.json" with {type:"json"};

test("the native service dispatcher registers only its implemented status handler",()=>{
 const service=catalog.operations.find(row=>row.name==="service")!;
 const db=new Database(":memory:");
 try{
  const expected=(db.query("select value from json_each(?1) where value = ?2").all(JSON.stringify(service.nativeHandlers),"resident::run_status") as {value:string}[]).map(row=>row.value);
  expect(service.nativeHandlers).toEqual(expected);
  expect(expected).toEqual(["resident::run_status"]);
 }finally{db.close();}
});
