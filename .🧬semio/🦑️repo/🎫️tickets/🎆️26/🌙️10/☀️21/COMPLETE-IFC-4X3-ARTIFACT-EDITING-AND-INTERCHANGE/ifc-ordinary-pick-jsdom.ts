import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFileSync} from "node:fs";
import {updates,app} from "./ifc-ordinary-pick-overlay.ts";
import cases from "./ifc-ordinary-pick-cases.json";
const source=process.env.IFC_PICK_BASELINE?readFileSync(app,"utf8"):updates.get(app)!;
const start=source.indexOf("function* lastPaintedFirst("),end=source.indexOf("const viewport = connectViewportInput",start);
assert.ok(start>=0&&end>start);
const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end))+"\nreturn pickFace;";
for(const row of cases){
 const dom=new JSDOM(`<select id=entity><option value=70>70</option><option value=71>71</option></select><textarea id=name>pending</textarea><canvas></canvas>`);
 const doc=dom.window.document,entity=doc.querySelector("select")!,draft=doc.querySelector("textarea")!,canvas=doc.querySelector("canvas")!;
 Object.defineProperties(canvas,{clientWidth:{value:100},clientHeight:{value:100},width:{value:100},height:{value:100}});canvas.getBoundingClientRect=()=>({left:0,top:0} as DOMRect);
 const view={},shown={view,width:100,height:100,faces:[{points:[[0,0,0],[10,0,0],[0,10,0]],paint:{opacity:1},target:row.target}]};let reads=0,draws=0;
 const keys=["pickGeneration","rendered","measuring","placedPreview","model","operation","measurementAvailable","entity","canvas","performance","hostContinuations","showEntityPage","readEntity","scheduleDraw"];
 const values=[0,shown,false,()=>view,{},undefined,()=>false,entity,canvas,{now:()=>0},{schedule:()=>{}},(target:string)=>{entity.value=target;},()=>{reads++;draft.value="reset";},()=>{draws++;}];
 const pick=Function(...keys,code)(...values);pick(row.x,row.y);
 assert.deepEqual({selected:entity.value,draft:draft.value,reads,draws},{selected:row.selected,draft:row.draft,reads:row.reads,draws:row.draws},row.name);dom.window.close();
}
console.log("ordinary pick cases passed");
