import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./journal-proof.json" with {type:"json"};

test("journal proof requires its live callback and reader",()=>{
 const db=new Database(":memory:"),query=db.query("SELECT ?1='open' AND ?2='live' AS accepted");
 try{for(const row of cases)expect(Boolean((query.get(row.callback,row.reader) as {accepted:number}).accepted)).toBe(row.accepted);}finally{db.close();}
});
