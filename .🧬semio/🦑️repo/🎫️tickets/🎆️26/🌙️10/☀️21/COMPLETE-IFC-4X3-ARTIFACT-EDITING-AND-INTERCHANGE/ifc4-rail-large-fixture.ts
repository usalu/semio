/** 🏙️ Builds a controlled IFC4 wall fixture above both small-model depth-proof limits. */
import assert from "node:assert/strict";
import specification from "./IFC4-RAIL-LARGE-CASE.json";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";

/** 📏 Scales only the amount of unrelated valid STEP data around the same proved wall. */
export async function buildRailLargeFixture() {
  const {before,after}=await buildRailMmFixture();
  const {firstId,count,recordType,insertBefore}=specification.padding;
  const rows=Array.from({length:count},(_,index)=>
    "#"+(firstId+index)+"="+recordType+"(("+index+".,0.,0.));",
  );
  rows.push(specification.quotedDecoy.record);
  const decoys=rows.join("\n")+"\n";
  const pad=(source:string)=>{
    const anchor="\n"+insertBefore;
    assert.equal(source.split(anchor).length,2);
    assert.ok(!source.includes("\n#"+firstId+"="));
    const offset=source.indexOf(anchor)+1;
    return source.slice(0,offset)+decoys+source.slice(offset);
  };
  return {before:pad(before),after:pad(after)};
}
