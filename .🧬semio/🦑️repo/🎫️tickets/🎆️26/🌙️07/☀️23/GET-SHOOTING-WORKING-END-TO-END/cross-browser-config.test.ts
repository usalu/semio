import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./cross-browser-vectors.json";
import schema from "./cross-browser-vectors.schema.json";
import {browserLaunchV1,modelStemV1} from "./cross-browser-config.ts";
test("browser engine admission preserves per-engine launch options",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1='chromium' then json('[\"--enable-unsafe-swiftshader\"]') when ?1 in ('firefox','webkit') then json('[]') else null end args");
 for(const row of fixture.cases){
  const found=oracle.get(row.engine) as {args:string|null};
  const expected=found.args===null?null:JSON.parse(found.args);
  expect(row.args,row.engine).toEqual(expected);
  if(expected===null)expect(()=>browserLaunchV1(row.engine)).toThrow();
  else expect(browserLaunchV1(row.engine)).toEqual({headless:true,args:expected,...(row.channel===null?{}:{channel:row.channel})});
 }
});

test("file labels remove only the GLB extension",()=>{for(const row of fixture.names)expect(modelStemV1(row.file)).toBe(row.stem)});
