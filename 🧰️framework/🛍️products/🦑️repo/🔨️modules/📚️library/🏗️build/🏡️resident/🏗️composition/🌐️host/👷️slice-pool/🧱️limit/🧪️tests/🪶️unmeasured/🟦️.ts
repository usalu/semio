/** 🪶️ Unmeasured bookings raise the prior to the host floor and cap it at the share of the available headroom beyond the reserve. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {sliceUnmeasuredBookingV1} from "../../🟨️.mjs";
import cases from "./🔣️.json" with {type:"json"};

test("unmeasured bookings match the independent SQLite headroom oracle",()=>{
 const db=new Database(":memory:");
 try {
  const query=db.query("select case when ?2 is null then max(?5,?1) else min(max(?5,?1),max(0,cast((?2-?3)*?4/10000 as integer))) end as value");
  for(const row of cases){
   const oracle=query.get(row.prior,row.available,row.reserve,row.share,row.floor) as {value:number};
   expect(oracle.value).toBe(row.expected);
   expect(sliceUnmeasuredBookingV1({unmeasuredMegabytes:row.prior,floorMegabytes:row.floor,availableMegabytes:row.available??undefined,reserveMegabytes:row.reserve,shareBasisPoints:row.share})).toBe(oracle.value);
  }
 } finally { db.close(); }
});
