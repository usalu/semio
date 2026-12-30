import {expect,test} from "bun:test";
import {resolve,dirname} from "node:path";
import {readFileSync} from "node:fs";
import {Box2,Vector2} from "three";
import {labelGridRender} from "./ifc-grid-labels-overlay.ts";
const renderer=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts");
if(process.env.IFC_GRID_LABELS_OVERLAY==="1")Bun.plugin({name:"grid-label-layout",setup(builder){
 builder.onLoad({filter:/render[.]ts$/u},({path})=>path===renderer?{contents:labelGridRender(readFileSync(path,"utf8")),loader:"ts",resolveDir:dirname(path)}:undefined);
}});
const {placeReferenceGridLabel}=await import(renderer);
test("grid labels use a clipped visible endpoint and avoid occupied rectangles",()=>{
 const view=new Box2(new Vector2(2,2),new Vector2(98,98)),box=(r:{left:number;top:number;right:number;bottom:number})=>new Box2(new Vector2(r.left,r.top),new Vector2(r.right,r.bottom));
 const first=placeReferenceGridLabel("A",[-20,50,0],[120,50,0],10,100,100,1,[]);
 expect(first).toBeDefined();
 expect(view.containsBox(box(first))).toBe(true);
 expect(first.y).toBe(50);
 const other=placeReferenceGridLabel("B",[-20,50,0],[120,50,0],10,100,100,1,[first]);
 expect(other).toBeDefined();
 expect(view.containsBox(box(other))).toBe(true);
 expect(box(first).intersectsBox(box(other))).toBe(false);
 expect(placeReferenceGridLabel("C",[-20,50,0],[120,50,0],10,100,100,1,[first,other])).toBeUndefined();
 expect(placeReferenceGridLabel("D",[-20,-30,0],[120,-30,0],10,100,100,1,[])).toBeUndefined();
 expect(placeReferenceGridLabel("E",[25,50,0],[29,50,0],10,100,100,1,[])).toBeUndefined();
});
