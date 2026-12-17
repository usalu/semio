import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
test("verified pair bindings admit only the unchanged selection",()=>{
 const db=new Database(":memory:");
 try{
  const q=db.query("SELECT ?1='doc' AND ?2=0 AND ?3='checkpoint' AND ?4='descriptor' AND ?5='baseline' AND ?6='pack' AND ?7='spr' AND ?8='aggregate' AS accepted");
  for(const row of fixture.cases){
   const values:(string|number)[]=["doc",0,"checkpoint","descriptor","baseline","pack","spr","aggregate"];
   const index:Record<string,number>={"scope":0,"expected-head":1,"checkpoint":2,"descriptor":3,"baseline":4,"pack":5,"spr":6,"aggregate":7};
   if(row.change!=="none")values[index[row.change]]=row.change==="expected-head"?1:"changed";
   expect(Boolean((q.get(...values) as {accepted:number}).accepted),row.change).toBe(row.accepted);
  }
 }finally{db.close();}
});
