/** 🧪️ Shared style transfer vectors. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../🧫️fixtures/🔣️.json";
import {styleChanges,styleOf,styleSource,type StyleLayer} from "../../🟦️.ts";

const layers=fixture.layers as readonly StyleLayer[];
for(const row of fixture.cases)test(`style transfer: ${row.name}`,()=>{
 const run=()=>styleChanges(layers,row.selection,styleOf(layers.find(layer=>layer.id===row.from)!,row.parts as "all"|"paint"));
 if(row.changes===null)expect(run).toThrow("locked");else expect(run()).toEqual(row.changes);
});

for(const row of fixture.copyCases)test(`copy source: ${row.name}`,()=>{
 expect(styleSource(layers,row.selection)?.id??null).toBe(row.source);
});

test("copy source selection agrees with SQLite order",()=>{
 const db=new Database(":memory:");
 try {
  db.run("CREATE TABLE layers(id TEXT PRIMARY KEY)");db.run("CREATE TABLE selection(id TEXT, position INTEGER)");
  const insert=(nodes:readonly StyleLayer[])=>{for(const layer of nodes){db.query("INSERT INTO layers VALUES (?)").run(layer.id);if(layer.children)insert(layer.children);}};
  insert(layers);
  for(const row of fixture.copyCases){
   db.run("DELETE FROM selection");row.selection.forEach((id,index)=>db.query("INSERT INTO selection VALUES (?,?)").run(id,index));
   const oracle=db.query("SELECT selection.id FROM selection JOIN layers USING(id) ORDER BY position LIMIT 1").values()[0]?.[0]??null;
   expect(oracle).toBe(row.source);expect(styleSource(layers,row.selection)?.id??null).toBe(oracle);
  }
 } finally {db.close();}
});
