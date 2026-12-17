import "./🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {growthReceiptMegabytesV1} from "../../growth-receipt.ts";
import rows from "./receipt.json" with {type:"json"};

test("growth receipts carry only the actually booked authorized amount",()=>{
 const db=new Database(":memory:"),query=db.query("select case when ?3>0 and ?3<=?1 and ?3>=coalesce(?2,?1) then ?3 else null end as accepted");
 try{for(const row of rows){expect(growthReceiptMegabytesV1(row.requested,row.floor??undefined,row.reserved)??null).toBe(row.accepted);expect((query.get(row.requested,row.floor,row.reserved) as {accepted:number|null}).accepted).toBe(row.accepted);}}finally{db.close();}
});
