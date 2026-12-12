import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./uploader-parking.json" with {type:"json"};
import schema from "./uploader-parking.schema.json" with {type:"json"};

const mayPark=(row:typeof rows[number])=>row.writer&&row.streams===0&&row.pins==="complete"&&row.mapping==="same"&&row.queue==="complete";
test("parking needs a writer and complete custody before dropping the reader",()=>{
 using db=new Database(":memory:");
 const valid=new Ajv({strict:true}).compile(schema);
 const independent=db.query("select ? and ?=0 and ?='complete' and ?='same' and ?='complete' as park");
 for(const row of rows){
  expect(valid(row),row.name).toBe(true);
  expect(mayPark(row),row.name).toBe(row.park);
  expect(Boolean((independent.get(+row.writer,row.streams,row.pins,row.mapping,row.queue) as {park:number}).park),row.name).toBe(row.park);
 }
});
