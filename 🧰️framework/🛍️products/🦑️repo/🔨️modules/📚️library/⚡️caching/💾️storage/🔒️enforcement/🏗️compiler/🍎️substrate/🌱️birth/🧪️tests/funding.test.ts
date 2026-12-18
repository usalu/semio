import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {darwinStageFundingHeldV1} from "../🎛️owner.ts";
import fixture from "./funding.json" with {type:"json"};

test("a stage is funded when the host ledger holds its own request charge, agreeing with SQLite",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture){const oracle=db.query("select ?1>=?2 and ?2<=?3 as funded").get(row.heldBytes,row.commitmentBytes,row.maximumPhysicalBytes) as {funded:number};expect(Boolean(oracle.funded),row.id).toBe(row.expected);expect(darwinStageFundingHeldV1(row),row.id).toBe(row.expected);}}finally{db.close();}
});
