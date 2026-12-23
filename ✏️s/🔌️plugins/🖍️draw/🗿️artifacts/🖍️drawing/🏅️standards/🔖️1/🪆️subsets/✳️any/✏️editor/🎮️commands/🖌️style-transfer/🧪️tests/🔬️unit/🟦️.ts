/** 🧪️ Shared style transfer vectors. */
import {expect,test} from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import {styleChanges,styleOf,type StyleLayer} from "../../🟦️.ts";

const layers=fixture.layers as readonly StyleLayer[];
for(const row of fixture.cases)test(`style transfer: ${row.name}`,()=>{
 const run=()=>styleChanges(layers,row.selection,styleOf(layers.find(layer=>layer.id===row.from)!,row.parts as "all"|"paint"));
 if(row.changes===null)expect(run).toThrow("locked");else expect(run()).toEqual(row.changes);
});
