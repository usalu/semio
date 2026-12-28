import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./🔣️.json";
import rows from "./🧪️vectors.json";
import {resolveLocalSiteClosureV1} from "./🟦️.ts";

test("local site closure requires an exact verified delivered set",()=>{
 const validate=new Ajv({strict:true}).compile(schema);using db=new Database(":memory:");
 for(const row of rows){const r=row.request,shape=validate(r);if(row.name==="hub configured")expect(shape).toBe(false);else expect(shape,row.name).toBe(true);
  const actual=(()=>{try{return resolveLocalSiteClosureV1(r as never)}catch{return null}})();
  if(row.expected!==null){const query="with recursive components as (select value c from json_each(?1)), closure(id) as (select json_extract(?2, '$.pluginId') union select dep.value from closure join components on json_extract(c, '$.pluginId')=closure.id join json_each(c, '$.dependsOn') dep union select json_extract(provider.c, '$.pluginId') from closure join components consumer on json_extract(consumer.c, '$.pluginId')=closure.id join json_each(consumer.c, '$.consumes') topic join components provider join json_each(provider.c, '$.contributes') offered on offered.value=topic.value) select id from closure order by id";const oracle=(db.query(query).all(JSON.stringify(r.verified),JSON.stringify(r.playground)) as {id:string}[]).map(x=>x.id);expect(oracle,row.name).toEqual(row.expected);}
  expect(actual,row.name).toEqual(row.expected);
 }
});
