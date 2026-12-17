import assert from "node:assert/strict";
import {Vector2,Vector3,Box3} from "three";
const {cases}=await Bun.file(import.meta.dir+"/orbital-sander-raster.json").json();
for(const row of cases.filter(x=>x.accepted)){const base=row.from?cases.find(x=>x.id===row.from):row,c={...base,...row,tool:{...base.tool,...row.tool}},[low,high]=c.stock,t=c.tool,n=Math.ceil((high[1]-low[1])/t.rowPitch),inner=t.padRadius-t.orbitRadius;assert.equal(n+1,row.expected.passes);
 const lines=Array.from({length:n+1},(_,i)=>{let y=low[1]+(high[1]-low[1])*i/n;return [new Vector2(low[0],y),new Vector2(high[0],y)];});
 for(let x=0;x<=50;x++)for(let y=0;y<=50;y++){const p=new Vector2(low[0]+(high[0]-low[0])*x/50,low[1]+(high[1]-low[1])*y/50);assert(lines.some(([a,b])=>{let v=b.clone().sub(a),u=Math.max(0,Math.min(1,p.clone().sub(a).dot(v)/v.lengthSq()));return p.distanceTo(a.clone().addScaledVector(v,u))<=inner+1e-12;}));}
 const stock=new Box3(new Vector3(...low),new Vector3(...high)),size=stock.getSize(new Vector3());assert(Math.abs(size.x*size.y*t.abrasionDepth-row.expected.maximumRemoval)<1e-12);assert(Math.abs(size.z-t.abrasionDepth-row.expected.remaining)<1e-12);
}
console.log("Three.js independently checked square-face coverage and the geometric removal bound");
