/** 🎭️ Clipping mask fixtures shared with Rust, checked against an independent Immer recipe. */
import {expect,test} from "bun:test";
import {produce} from "immer";
import cases from "../🧫️fixtures/🔣️.json";
import {clippingMask,type ClipLayer,type ClipOperation} from "../../🟦️.ts";

for(const row of cases)test(row.name,()=>{
  const run=()=>clippingMask(row.before as ClipLayer[],row.ids,row.operation as ClipOperation,{id:"group"});
  if(row.error){expect(run).toThrow();return;}
  expect(run()).toEqual(row.after as ClipLayer[]);
  const oracle=produce(row.before as ClipLayer[],draft=>{
    const named=draft.find(layer=>row.ids.includes(layer.id))!;
    if(row.operation==="releaseClippingMask"){delete named.attributes.compositing;return;}
    if(row.ids.length===1){named.attributes.compositing={mask:{mode:"clip"}};return;}
    const children=draft.filter(layer=>row.ids.includes(layer.id));
    draft.splice(0,children.length,{id:"group",kind:"group",locked:false,attributes:{compositing:{mask:{mode:"clip"}}},children});
  });
  expect(oracle).toEqual(row.after as ClipLayer[]);
});
