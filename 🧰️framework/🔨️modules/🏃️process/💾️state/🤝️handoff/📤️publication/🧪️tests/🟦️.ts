import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import cases from"./🔣️.json" with{type:"json"};
import{nextPersistentStatePublicationV1}from"../🟦️.ts";

test("State publication requires the durable prerequisites at every restart",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema);
 try{
  const reference=db.query(`select case
   when ?1!='exact' or 'foreign' in (?2,?3,?4,?5,?6,?7) then 'refuse'
   when ?2='absent' and ?3='owned' and ?4='exact' and ?5='destination' and ?6='exact'
      then case ?7 when 'committed' then 'settle' else 'commit' end
   when ?7!='reserved' or ?6!='absent' then 'refuse'
   when ?2='absent' and ?3='owned' and ?4='exact'
      then case ?5 when 'unobserved' then 'observe-data' when 'original' then 'bind-data' when 'destination' then 'bind-outer' else 'refuse' end
   when ?4!='absent' or ?5!='unobserved' then 'refuse'
   when ?3='verified' then case ?2 when 'verified' then 'finish-install' else 'qualify-native' end
   when ?3='absent' then case ?2 when 'verified' then 'install' else 'stage' end
   else 'refuse' end as action`);
  for(const row of cases){
   const o=row.observation;
   expect(validate(o)).toBe(true);
   expect((reference.get(o.authority,o.stage,o.backing,o.nativeReceipt,o.dataBinding,o.outerBinding,o.charge) as{action:string}).action).toBe(row.action);
   expect<string>(nextPersistentStatePublicationV1(o)).toBe(row.action);
  }
  expect(()=>nextPersistentStatePublicationV1({...cases[0].observation,extra:true})).toThrow();
 }finally{db.close();}
});
