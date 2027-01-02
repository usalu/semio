import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "../🧫️fixtures/🔣️.json";
import {duplicateSelection} from "../../🟦️.ts";
for(const row of cases)test(row.name,()=>{
 const run=()=>duplicateSelection(row.mutations,row.ids);
 if(row.selection===null)expect(run).toThrow();else expect(run()).toEqual(row.selection);
});
test("root copy selection agrees with independent SQLite joins",()=>{
 const db=new Database(":memory:");try {
  db.run("CREATE TABLE copies(pos INTEGER,root TEXT)");db.run("CREATE TABLE identities(pos INTEGER,source TEXT,target TEXT)");db.run("CREATE TABLE selection(pos INTEGER,root TEXT)");
  for(const row of cases){db.run("DELETE FROM copies");db.run("DELETE FROM identities");db.run("DELETE FROM selection");row.ids.forEach((id,index)=>db.query("INSERT INTO selection VALUES (?,?)").run(index,id));row.mutations.forEach((op,index)=>{if(op.mutation!=="duplicateLayer")return;db.query("INSERT INTO copies VALUES (?,?)").run(index,op.layerId);op.identities!.forEach(id=>db.query("INSERT INTO identities VALUES (?,?,?)").run(index,id.source,id.target));});
   const found=db.query("SELECT i.target FROM selection s JOIN copies c ON c.root=s.root JOIN identities i ON i.pos=c.pos AND i.source=c.root GROUP BY i.target ORDER BY min(s.pos)").values().flat();
   if(row.selection===null)expect(found.length).toBeLessThan(row.mutations.length);else expect(found).toEqual(duplicateSelection(row.mutations,row.ids));
  }
 }finally{db.close();}
});
