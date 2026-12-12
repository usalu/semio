import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
const rows=await Bun.file(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/unreachable-messages.json")).json() as {name:string;total:number;floor:number;unmanaged:number;possible:number;minimum:number;seconds:number}[];
const api=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"));
test("unreachable messages distinguish unmanaged estimate from effective policy bound",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){
  expect(db.query("select ?1 > ?2 and ?3 >= 0 and ?2 <= ?4 - ?5 as valid").get(row.minimum,row.possible,row.unmanaged,row.total,row.floor)).toEqual({valid:1});
  for(const language of ["en","de"] as const){
   const error=api.formatHostCapacityErrorV1(language,"memoryUnreachable",{operation:"command",...row});
   const waiting=api.formatHostCapacityV1(language,"waitingUnreachable",{reachable:row.possible});
   expect(error,row.name).toContain(String(row.possible));expect(error,row.name).toContain(String(row.unmanaged));
   expect(error+waiting,row.name).not.toContain("other applications");expect(error+waiting,row.name).not.toContain("anderen Anwendungen");
   expect(error+waiting,row.name).not.toContain("other programs");expect(error+waiting,row.name).not.toContain("andere Programme");
   expect((error+waiting).toLowerCase(),row.name).toContain(language==="en"?"policy":"richtlinie");
  }
 }}finally{db.close();}
});
