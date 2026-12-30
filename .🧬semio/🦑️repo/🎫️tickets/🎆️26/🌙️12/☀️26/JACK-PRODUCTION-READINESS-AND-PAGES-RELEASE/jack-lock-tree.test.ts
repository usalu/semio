import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {requireJackLockTreeCutV1} from "./jack-canonical-cut";
import rows from "./jack-lock-tree.json" with {type:"json"};
const baseline={writes:["app/README","lsp/Cargo.lock"],deletes:["old.txt"]};
const reported={writes:["jack/Cargo.lock","lsp/Cargo.lock"],deletes:["retired/Cargo.lock"]};
for(const [name,writes,deletes,accepted] of rows as [string,string[],string[],boolean][]){
 test(name,()=>{
  const candidate={writes,deletes},db=new Database(":memory:");
  try{
   const expected=db.query(`with original(kind,path) as (
     select 'writes',value from json_each(?1,'$.writes') union select 'deletes',value from json_each(?1,'$.deletes')
     union select 'writes',value from json_each(?2,'$.writes') union select 'deletes',value from json_each(?2,'$.deletes')
   ), observed(kind,path) as (
     select 'writes',value from json_each(?3,'$.writes') union select 'deletes',value from json_each(?3,'$.deletes')
   )
   select not exists(select * from original except select * from observed)
      and not exists(select * from observed except select * from original) as accepted`).get(JSON.stringify(baseline),JSON.stringify(reported),JSON.stringify(candidate)) as {accepted:number};
   expect(Boolean(expected.accepted)).toBe(accepted);
   const verify=()=>requireJackLockTreeCutV1(baseline,reported,candidate);
   if(accepted)expect(verify).not.toThrow();else expect(verify).toThrow();
  }finally{db.close()}
 });
}
