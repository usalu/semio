/** 🐘️ The generated large documents of the drawing latency bench, checked against independent rectangle math. */
import {test,expect} from "bun:test";
import {Box2,Vector2} from "three";
import spec from "../🧫️fixtures/🐘️large-document/🔣️.json";

test("generated documents match the fixture",()=>{
 for(const row of spec.cases){
  const square=[[0,0],[spec.edge,0],[spec.edge,spec.edge],[0,spec.edge]] as const;
  const layers=Array.from({length:row.layers},(_,index)=>({x:(index%spec.columns)*spec.spacing,y:Math.floor(index/spec.columns)*spec.spacing}));
  expect([layers.length,layers.length*square.length,layers.length*(square.length+1)]).toEqual([row.layers,row.anchors,row.segments]);
  const last=layers.at(-1)!,box=new Box2().setFromPoints(square.map(([x,y])=>new Vector2(x+last.x,y+last.y)));
  expect([box.min.x,box.min.y,box.max.x,box.max.y]).toEqual(row.lastBounds);
 }
});
