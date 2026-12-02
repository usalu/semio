/** 🧮️ Contract: the pool starts as many slice reads as the host can carry, equal to an independent SQL model: the memory it can give them (available now plus what the running reads hold, above the floor) divided by the largest of the learned peak, the largest running reservation, the unlearned size and the minimum booking, at least one and at most the maximum; an unknown host runs one read; the incident of 08:45 (a plan reserved 6357 MB, 3.9 GB available) runs one.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {sliceConcurrencyV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";

type Row={name:string;host:number;floor:number;peak:number;unlearned:number;minimum:number;maximum:number;available:number|null;held:number;largest:number;want:number};
const base={floor:2048,unlearned:2048,minimum:2048,available:null,held:0,largest:0};
const rows:Row[]=[
 {...base,name:"16 GB host, peak 8234: one read",host:16384,peak:8234,maximum:2,want:1},
 {...base,name:"16 GB host, peak 5000: two reads",host:16384,peak:5000,maximum:2,want:2},
 {...base,name:"16 GB host, peak 5000, maximum 4: still two reads",host:16384,peak:5000,maximum:4,want:2},
 {...base,name:"64 GB host, peak 6000: capped by the maximum",host:65536,peak:6000,maximum:4,want:4},
 {...base,name:"a read never measured counts at the unlearned size",host:16384,peak:0,unlearned:6000,maximum:4,want:2},
 {...base,name:"an unknown host runs one read",host:0,peak:3000,maximum:4,want:1},
 {...base,name:"a tiny host still runs one read",host:3000,peak:3000,maximum:4,want:1},
 {...base,name:"the incident: a running plan reserved 6357 MB, 3892 MB available, 3595 MB held",host:16384,peak:3000,maximum:2,available:3892,held:3595,largest:6357,want:1},
 {...base,name:"plenty available beside a small running read: two reads",host:16384,peak:3000,maximum:2,available:9000,held:2000,largest:3000,want:2},
 {...base,name:"little available and nothing running: one read",host:16384,peak:3000,maximum:2,available:2500,held:0,largest:0,want:1},
];
test("the number of concurrent slice reads equals the SQL model",()=>{
 const db=new Database(":memory:");
 try{
  const sql=db.query("select max(1,min(?10,cast(max(0,(case when ?5 is null then ?1 else min(?1,?5+?6) end)-?2)/max(case when ?3>0 then ?3 else ?4 end,?7,?8,1) as integer))) as n,?1>0 as known");
  for(const row of rows){
   const model=sql.get(row.host,row.floor,row.peak,row.unlearned,row.available,row.held,row.largest,row.minimum,0,row.maximum) as {n:number;known:number};
   const expected=model.known?model.n:1;
   expect(sliceConcurrencyV1({hostMegabytes:row.host,floorMegabytes:row.floor,peakMegabytes:row.peak,unlearnedMegabytes:row.unlearned,minimumMegabytes:row.minimum,maximum:row.maximum,...row.available===null?{}:{availableMegabytes:row.available},heldMegabytes:row.held,largestMegabytes:row.largest}),row.name).toBe(expected);
   expect(expected,row.name).toBe(row.want);
  }
 }finally{db.close();}
});
