import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import ts from "typescript";
import { extent } from "d3-array";
const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx";
const source=readFileSync(path,"utf8"), start=source.indexOf("function linesBox("), end=source.indexOf("\n}",start)+2;
assert(start>=0&&end>start);
const js=ts.transpileModule(source.slice(start,end),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const actual=Function(js+";return linesBox;")();
const previous=(lines,size)=>{const xs=lines.flatMap(line=>line.stops.map(stop=>stop.x)),left=xs.length?Math.min(...xs):0,bottom=lines.at(-1);return {left,width:(xs.length?Math.max(...xs)-left:0)+size/2,height:bottom?bottom.top+bottom.height:size};};
for(const count of [0,1,16384,160000]){const stops=Array.from({length:count},(_,offset)=>({offset,x:offset%2?offset:-offset})),lines=[{top:5,height:20,stops}],[lo,hi]=extent(stops,s=>s.x),got=actual(lines,12);assert.deepEqual(got,{left:lo??0,width:(hi===undefined?0:hi-lo)+6,height:25});if(count<160000)assert.deepEqual(got,previous(lines,12));else assert.throws(()=>previous(lines,12),RangeError);}
const lines=[{top:0,height:20,stops:Array.from({length:16384},(_,offset)=>({offset,x:offset}))}];
for(const f of [previous,actual]){for(let i=0;i<20;i++)f(lines,12);const t=performance.now();for(let i=0;i<100;i++)f(lines,12);console.log(f===previous?"previous":"scan",(performance.now()-t).toFixed(2),"ms / 100");}
console.log("independent d3 bounds and large-argument regression passed");
