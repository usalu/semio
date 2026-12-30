import assert from "node:assert/strict";
import Ajv from "ajv";
import { Vector3 } from "three";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost";
const {inkItemHits,inkItemBounds,eraseInkStrokeEventsAtPoint,eraseInkStrokePointEventsNearPoint}=await import(pathToFileURL(resolve(root,"📐️ink-geometry/🟦️.ts")).href);
const rows=JSON.parse(await readFile(new URL("🧫️rotated-eraser.json",import.meta.url),"utf8"));
const schema=JSON.parse(await readFile(new URL("🧬️rotated-eraser.schema.json",import.meta.url),"utf8"));
const validate=new Ajv().compile(schema); assert.ok(validate(rows),JSON.stringify(validate.errors));
const errors=[];
for(const row of rows){
 const block={id:"stroke",kind:"stroke",x:0,y:0,width:100,height:1,rotation:row.rotation,points:[[0,0],[100,0]],strokeWidth:2,visible:true,locked:false,name:"stroke",color:[0,0,0,1]};
 const doc={id:"fixture",blocks:[block]}; const [x,y]=row.point;
 assert.equal(inkItemHits(block,x,y),row.expectedHit,`${row.id}: existing visual hit`);
 const whole=eraseInkStrokeEventsAtPoint(doc,x,y,0).length>0;
 const point=eraseInkStrokePointEventsNearPoint(doc,x,y,1).length>0;
 console.log(JSON.stringify({id:row.id,visibleHit:row.expectedHit,whole,point}));
 if(whole!==row.expectedHit || point!==row.expectedHit) errors.push(row.id);
}

const axis=new Vector3(0,0,1);
function world(block,point){const b=inkItemBounds(block),cx=b.x+b.width/2,cy=b.y+b.height/2;const p=new Vector3(block.x+point[0]-cx,block.y+point[1]-cy,0).applyAxisAngle(axis,block.rotation*Math.PI/180);return [cx+p.x,cy+p.y];}
for(const angle of [0,45,90,180,-90]){
 const source={id:"stroke",kind:"stroke",x:20,y:30,width:100,height:1,rotation:angle,points:[[0,0],[100,0]],strokeWidth:2,visible:true,locked:false,name:"stroke",color:[0,0,0,1]};
 const [x,y]=world(source,[50,0]);
 const changes=eraseInkStrokePointEventsNearPoint({id:"fixture",blocks:[source]},x,y,10);
 assert.equal(changes.length,2,`cut must keep both fragments: ${angle}`);
 const fragments=changes.map(e=>e.block);
 for(const fragment of fragments){
  assert.equal(fragment.strokeWidth,source.strokeWidth);
  for(const point of fragment.points){const a=world(source,point),b=world(fragment,point);assert.ok(Math.hypot(a[0]-b[0],a[1]-b[1])<1e-8,`fragment world position: ${angle}`);}
 }
 for(const protectedStroke of [{...source,locked:true},{...source,visible:false}]){
  const doc={id:"fixture",blocks:[protectedStroke]};
  assert.deepEqual(eraseInkStrokeEventsAtPoint(doc,x,y,0),[]);
  assert.deepEqual(eraseInkStrokePointEventsNearPoint(doc,x,y,10),[]);
 }
}
console.log("fragment world geometry retained across five angles (Three.js oracle)");
assert.deepEqual(errors,[],"erasers must follow the drawn stroke");
