/** 🧮️ SQLite independently checks the language-neutral reserved receipt boundary. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import law from "./reserved-wire.json" with {type:"json"};
test("preissued physical return retains its funded debit",()=>{
 const db=new Database(":memory:");
 try{const row=db.query("select ?1 - ?2 as fresh, ?3 - (?1 - ?2) as remaining, (?1 > ?3) as physicalExceedsGrant, ((?1 - ?2) <= ?3) as receiptAccepted").get(law.oracle.physical,law.oracle.reserved,law.oracle.grant) as {fresh:number;remaining:number;physicalExceedsGrant:number;receiptAccepted:number};
 expect(row).toEqual({fresh:law.oracle.fresh,remaining:law.oracle.remaining,physicalExceedsGrant:Number(law.expectedPhysicalExceedsGrant),receiptAccepted:Number(law.expectedReceiptAccepted)});
 }finally{db.close();}
});