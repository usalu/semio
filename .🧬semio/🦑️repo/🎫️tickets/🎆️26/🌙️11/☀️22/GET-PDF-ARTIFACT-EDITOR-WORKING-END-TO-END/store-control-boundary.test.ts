import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./store-control-boundary.json" with {type:"json"};
test("the snapshot receiver and implementation share the issued retirement control",()=>{
 const db=new Database(":memory:");
 try {
  for(const name of ["consumer","implementation","facade","native"] as const){
   const source=readFileSync(fixture.paths[name],"utf8");
   const result=db.query("select instr(?1,?2)>0 as found").get(source,fixture.symbols[name]);
   expect(result,name).toEqual({found:1});
  }
  const consumer=readFileSync(fixture.paths.consumer,"utf8");
  expect(db.query("select instr(?1,?2)=0 as absent").get(consumer,fixture.symbols.stale)).toEqual({absent:1});
 } finally {db.close();}
});
