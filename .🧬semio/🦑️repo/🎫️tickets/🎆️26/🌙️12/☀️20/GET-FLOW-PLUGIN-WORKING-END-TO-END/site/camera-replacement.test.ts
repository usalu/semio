import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./camera-replacement.schema.json" with {type:"json"};
import fixture from "./camera-replacement.json" with {type:"json"};

test("camera replacement set lookup agrees with independent relational overlap",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const result=db.query("select case when ?1 or (json_array_length(?2)=0 and json_array_length(?3)>1) or (json_array_length(?2)>0 and json_array_length(?3)>0 and not exists(select 1 from json_each(?2) a join json_each(?3) b on a.value=b.value)) then ?4 else ?5 end camera").get(Number(row.first),JSON.stringify(row.shown),JSON.stringify(row.incoming),row.sceneCamera,row.localCamera) as {camera:number|null};
  const shown=new Set(row.shown),replaced=shown.size>0&&row.incoming.length>0&&!row.incoming.some(id=>shown.has(id));
  const actual=row.first||(row.shown.length===0&&row.incoming.length>1)||replaced?row.sceneCamera:row.localCamera;
  expect(result.camera,row.id).toBe(row.expected);expect(actual,row.id).toBe(result.camera);
 }}finally{db.close()}
});
