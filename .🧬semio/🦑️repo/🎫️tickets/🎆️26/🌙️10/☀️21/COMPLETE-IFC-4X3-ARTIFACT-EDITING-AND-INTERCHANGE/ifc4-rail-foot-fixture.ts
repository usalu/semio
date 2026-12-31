/** 📐 Constructs physically equivalent native foot wall source and the expected six-token edit. */
import assert from "node:assert/strict";
import inch from "./IFC4-INCH-WALL-CASE.json";
import imperial from "./ifc4-wall-imperial-cases.json";
import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";

type Field={id:number;before:string;after:string};
function change(source:string,field:Field):string{
  const rows=source.split("\n"),index=rows.findIndex(row=>row.startsWith("#"+field.id+"="));
  assert.ok(index>=0);
  assert.equal(rows[index].split(field.before).length,2,"Unexpected exact source #"+field.id);
  rows[index]=rows[index].replace(field.before,()=>field.after);
  return rows.join("\n");
}

/** 🧱 Returns authored foot geometry and its independently bounded quantity edit. */
export async function buildRailFootFixture(){
  const initial=await buildRailInchFixture(),before=imperial.foot.edits.reduce(change,initial.before);
  const fields=inch.edit.map(field=>{
    if(field.id===214)return {...field,before:",10.);",after:",12.);"};
    if(field.id===627)return {...field,before:",10.,$);",after:",12.,$);"};
    return field;
  });
  return {before,after:fields.reduce(change,before)};
}
