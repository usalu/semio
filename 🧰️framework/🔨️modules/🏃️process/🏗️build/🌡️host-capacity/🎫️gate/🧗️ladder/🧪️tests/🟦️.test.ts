import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const oracle=`with x as (select json(?1) g,json(?2) l,?3 modified,?4 now)
select case when modified<json_extract(g,'$.admittedAtMs') or modified>now
  or json_type(l,'$.priority') is not null and json_extract(g,'$.priority')!='batch'
  or json_type(l,'$.servingSinceMs') is not null and (json_extract(l,'$.servingSinceMs')<json_extract(g,'$.admittedAtMs')
    or json_extract(l,'$.servingSinceMs')>modified or json_extract(g,'$.operation')!='interactive-service')
 then g else json_patch(g,case when json_type(l,'$.servingSinceMs') is not null and (json_type(g,'$.rebuildBookedAtMs') is not null
    or json_extract(g,'$.phase')='rebuild' or json_type(g,'$.lentSinceMs') is not null)
   then json_remove(l,'$.servingSinceMs') else l end) end projected from x`;

test("native ladder vectors derive a closed current projection independently in SQLite",()=>{
 const database=new Database(":memory:");
 const validate=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/GrantLadder"});
 try{
  for(const row of fixture){
   const result=database.query(oracle).get(JSON.stringify(row.grant),JSON.stringify(row.ladder),row.modified,row.now) as {projected:string};
   expect(JSON.parse(result.projected),row.id).toEqual(row.expected);
   expect(validate(row.ladder),row.id).toBe(true);
  }
 }finally{database.close();}
});
