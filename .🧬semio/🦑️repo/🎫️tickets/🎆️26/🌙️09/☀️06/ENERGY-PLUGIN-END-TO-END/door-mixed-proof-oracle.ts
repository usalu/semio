import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {Box2, Plane, Vector2, Vector3, ShapeUtils} from "three";
import Ajv from "ajv";
import polygonClipping from "polygon-clipping";
const input=JSON.parse(readFileSync(new URL("./door-mixed-proof-cases.json",import.meta.url),"utf8"));
const schema=JSON.parse(readFileSync(new URL("./door-mixed-proof.schema.json",import.meta.url),"utf8"));
assert.ok(new Ajv({strict:false}).validate(schema,input));
const {cases}=input;
const v=(p:number[])=>new Vector3(p[0],p[1],p[2]);
const polygon=(points:Vector2[])=>[[...points.map(p=>[p.x,p.y]),[points[0]!.x,points[0]!.y]]];
const measure=(multi:any)=>multi.reduce((total:number,poly:number[][][])=>total+poly.reduce((sum:number,ring:number[][],i:number)=>sum+(i===0?1:-1)*Math.abs(ShapeUtils.area(ring.map(([x,y])=>new Vector2(x,y)))),0),0);
function check(scene:any,mixed:boolean):boolean{
 const host=scene.host.map(v),origin=host[0]!,normal=new Vector3().crossVectors(host[1]!.clone().sub(origin),host[2]!.clone().sub(origin)).normalize(),plane=new Plane().setFromNormalAndCoplanarPoint(normal,origin);
 const horizontal=new Vector3(-normal.y,normal.x,0).normalize(),upward=new Vector3().crossVectors(normal,horizontal),flat=(p:Vector3)=>new Vector2(p.clone().sub(origin).dot(horizontal),p.clone().sub(origin).dot(upward));
 if(mixed){for(let i=0;i<scene.rows.length;i++){const row=scene.rows[i];if(row.kind==="door"&&(row.id===10||scene.rows.some((other:any,j:number)=>i!==j&&other.id===row.id)))return false}}
 if(mixed){for(const pair of scene.pairs??[]){if(pair.id<pair.partner&&(pair.id===10||pair.partner===10)){const other=pair.id===10?pair.partner:pair.id;if(scene.rows.some((row:any)=>row.host===other))return false}}}
 const hostPoints=host.map(flat),boundary=new Box2().setFromPoints(hostPoints),rows=scene.rows.filter((row:any)=>row.host===10),polygons:any[]=[];
 for(let index=0;index<rows.length;index++){
  const row=rows[index];let points:Vector3[]=row.vertices.map(v);
  if(!points.length){const count=rows.length,bay=(boundary.max.x-boundary.min.x)/count,center=boundary.min.x+(index+.5)*bay,width=row.areaM2/Math.max(row.heightM,1e-3),base=boundary.min.y+row.sillHeightM;points=[[center-width/2,base],[center+width/2,base],[center+width/2,base+row.heightM],[center-width/2,base+row.heightM]].map(([x,y])=>origin.clone().addScaledVector(horizontal,x!).addScaledVector(upward,y!))}
  if(points.length<3||points.some(p=>!Number.isFinite(p.x+p.y+p.z)||Math.abs(plane.distanceToPoint(p))>1e-6))return false;
  if(!mixed)continue;
  if(![row.areaM2,row.heightM,row.sillHeightM].every(Number.isFinite)||row.areaM2<=0||row.heightM<=0||row.sillHeightM<0)return false;
  const projected=points.map(flat),candidate=polygon(projected);
  if(Math.abs(ShapeUtils.area(projected))<.01||measure(polygonClipping.difference(candidate as any,polygon(hostPoints) as any))>1e-8)return false;
  if(polygons.some(other=>measure(polygonClipping.intersection(other,candidate as any))>1e-8))return false;
  polygons.push(candidate);
 }
 if(mixed&&rows.reduce((sum:number,row:any)=>sum+row.areaM2,0)>Math.abs(ShapeUtils.area(hostPoints))+1e-6)return false;
 return true;
}
for(const c of cases){const mixed=c.original.rows.some((r:any)=>r.kind==="door"&&r.host===10);assert.equal(check(c.original,mixed)&&check(c.candidate,mixed),c.accept,c.name)}
console.log(`Three.js checked ${cases.length} mixed and window-only geometry cases`);
