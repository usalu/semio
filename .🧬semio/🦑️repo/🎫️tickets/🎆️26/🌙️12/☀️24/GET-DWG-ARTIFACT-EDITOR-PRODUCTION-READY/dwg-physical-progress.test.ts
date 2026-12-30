import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import Ajv from "ajv";
import fixture from "./dwg-physical-progress.json" with {type:"json"};
import schema from "./dwg-physical-progress.schema.json" with {type:"json"};

test("held decode observations remain bound across proposed hops",async()=>{
 const {validateJsonSchemaSubset}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
 const ajv=new Ajv({strict:true}),validate=ajv.compile(schema);
 expect(validate(fixture),ajv.errorsText(validate.errors)).toBe(true);
 expect(validateJsonSchemaSubset(schema,fixture)).toEqual([]);
 const invalid=structuredClone(fixture) as any;invalid.cases[0].event.extra="untrusted";
 expect(validate(invalid)).toBe(false);expect(validateJsonSchemaSubset(schema,invalid).length).toBeGreaterThan(0);
 const db=new Database(":memory:");
 try{
  const query=db.query(`select (?1 and ?2 and ?3=?4 and ?5=?6 and ?7=?8 and ?9=?10
   and (length(?9)<20 or (length(?9)=20 and ?9<='18446744073709551615'))
   and (length(?10)<20 or (length(?10)=20 and ?10<='18446744073709551615'))
   and ?11='decode' and ?12='physical-decode' and ?13 in ('PageData','Page','RecordData','Record','Geometry')
   and ?14 and ?15 and ?16) accepted`);
  const admit=(held:typeof fixture.cases[number]["held"],event:typeof fixture.cases[number]["event"])=>held.active&&held.parentLive&&held.operationId===event.operationId&&held.generation===event.generation&&held.instanceId===event.instanceId&&held.seq===event.seq&&BigInt(held.seq)<=18446744073709551615n&&BigInt(event.seq)<=18446744073709551615n&&event.stage==="decode"&&event.kind==="physical-decode"&&["PageData","Page","RecordData","Record","Geometry"].includes(event.step)&&event.funded&&event.returned&&event.nonterminal;
  for(const row of fixture.cases){
   const h=row.held,e=row.event,result=query.get(Number(h.active),Number(h.parentLive),h.operationId,e.operationId,h.generation,e.generation,h.instanceId,e.instanceId,h.seq,e.seq,e.stage,e.kind,e.step,Number(e.funded),Number(e.returned),Number(e.nonterminal)) as {accepted:number};
   expect(Boolean(result.accepted),row.name).toBe(row.accepted);
   for(const hop of ["rust","actor","renderer"]){const copy=structuredClone(e);expect(admit(h,copy),row.name+" "+hop).toBe(row.accepted);}
   if(row.accepted)expect(admit({...h,active:false},e),row.name+" after release").toBe(false);
  }
 }finally{db.close();}
});
