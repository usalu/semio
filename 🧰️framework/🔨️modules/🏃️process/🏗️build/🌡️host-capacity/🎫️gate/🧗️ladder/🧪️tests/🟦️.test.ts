import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const oracle=`with input as (select json(?1) grant,json(?2) ladder,?3 modified,?4 now),
fields as (select key,value,type from input,json_each(ladder)),
shape as (
 select json_type(ladder)='object'
   and (select count(*)=count(distinct key) from fields)
   and not exists(select 1 from fields where
     not (key='priority' and value='speculative' or key in ('heavy','pausable') and type in ('true','false')
       or key='servingSinceMs' and type='integer' and value>=0)) valid
 from input
), status as (
 select coalesce(valid and modified between json_extract(grant,'$.admittedAtMs') and now
   and (json_type(ladder,'$.priority') is null or json_extract(grant,'$.priority')='batch')
   and (json_type(ladder,'$.servingSinceMs') is null or json_extract(grant,'$.operation')='interactive-service'
     and json_extract(ladder,'$.servingSinceMs') between json_extract(grant,'$.admittedAtMs') and modified),0) accepted,
   case when json_type(grant,'$.rebuildBookedAtMs') is not null or json_extract(grant,'$.phase')='rebuild'
     or json_type(grant,'$.lentSinceMs') is not null then json_remove(ladder,'$.servingSinceMs') else ladder end projected
 from input,shape
)
select accepted, case when accepted then projected else '{}' end overlay from status`;

test("native ladder vectors derive a closed current projection independently in SQLite",()=>{
 const database=new Database(":memory:");
 const validate=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/GrantLadder"});
 try{
  for(const row of fixture.cases){
   const base={...fixture.base,...row.grant};
   const result=database.query(oracle).get(JSON.stringify(base),row.wire,row.modified??fixture.modified,fixture.now) as {accepted:number;overlay:string};
   expect({accepted:!!result.accepted,overlay:JSON.parse(result.overlay)},row.name).toEqual({accepted:row.accepted,overlay:row.overlay});
   if(row.accepted)expect(validate(JSON.parse(row.wire!)),row.name).toBe(true);
   expect({...base,...JSON.parse(result.overlay)}.reservedMegabytes,row.name).toBe(fixture.base.reservedMegabytes);
  }
 }finally{database.close();}
});
