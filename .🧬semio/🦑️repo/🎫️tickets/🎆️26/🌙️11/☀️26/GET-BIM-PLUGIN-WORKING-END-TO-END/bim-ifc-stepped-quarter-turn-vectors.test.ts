import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {Box3,Matrix4,Vector3} from "three";
const v=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-stepped-quarter-turn.vectors.json"),"utf8"));
const close=(a:number,b:number)=>Number.isFinite(a)&&Number.isFinite(b)&&Math.abs(a-b)<1e-8;
const box=(x0:number,x1:number,y0:number,y1:number,z0:number,z1:number,m:Matrix4)=>new Box3(new Vector3(x0,y0,z0),new Vector3(x1,y1,z1)).applyMatrix4(m);
const same=(a:Box3,b:Box3)=>["x","y","z"].every(k=>close(a.min[k],b.min[k])&&close(a.max[k],b.max[k]));
const from=(b:number[][])=>new Box3(new Vector3(b[0][0],b[1][0],b[2][0]),new Vector3(b[0][1],b[1][1],b[2][1]));
const frame=(origin:number[],heading:number)=>new Matrix4().makeTranslation(...origin).multiply(new Matrix4().makeRotationZ(heading));
function recognize(w:any) {
 const {first:a,second:b,width,thickness}=w,h=a.riserHeight,g=a.tread;
 if(!Number.isInteger(a.risers)||!Number.isInteger(b.risers)||a.risers<2||b.risers<2||width<=0||thickness<=0||
 !close(h,b.riserHeight)||!close(g,b.tread)||!close(Math.max(.62-2*h,g),g))return false;
 const angle=b.heading-a.heading,sign=close(Math.sin(angle),1)?1:close(Math.sin(angle),-1)?-1:0;
 if(!sign||!close(Math.cos(angle),0)||!close(b.origin[2]-a.origin[2],a.risers*h))return false;
 const firstFrame=frame(a.origin,a.heading),inFirst=new Vector3(...b.origin).applyMatrix4(firstFrame.clone().invert());
 const landingDepth=inFirst.x-(a.risers-1)*g+width/2;
 if(!close(inFirst.y,sign*width/2)||landingDepth<width-1e-8)return false;
 const compare=(actual:number[][][],expected:Box3[])=>actual.length===expected.length&&actual.every((raw:number[][])=>{
  const k=expected.findIndex(e=>same(from(raw),e));if(k<0)return false;expected.splice(k,1);return true;
 });
 const treads=(p:any)=>{const m=frame(p.origin,p.heading);return Array.from({length:p.risers-1},(_,n)=>box(n*g,(n+1)*g,-width/2,width/2,(n+1)*h-thickness,(n+1)*h,m));};
 const foot=(a.risers-1)*g,landing=box(foot,foot+landingDepth,-width/2,width/2,a.risers*h-thickness,a.risers*h,firstFrame);
 return compare(a.boxes,treads(a))&&compare(b.boxes,treads(b))&&compare(w.landing.boxes,[landing]);
}
test("IFC measured boxes exactly match a native quarter-turn run",()=>{expect(recognize(v)).toBe(true);});
test("rejects a missing tread, displaced flight, changed landing, and nonrepresentable rise",()=>{
 for(const mutate of [(x:any)=>x.first.boxes.pop(),(x:any)=>x.second.origin[0]+=.01,(x:any)=>x.landing.boxes[0][0][1]+=.01,(x:any)=>x.second.riserHeight+=.01,(x:any)=>x.first.tread=x.second.tread=.25]){
  const x=structuredClone(v);mutate(x);expect(recognize(x)).toBe(false);
 }
});

test("right-hand turn and rotated building keep exact run geometry",()=>{
 const right=structuredClone(v);right.second.origin[1]*=-1;right.second.heading*=-1;
 for(const b of right.second.boxes){const [lo,hi]=b[1];b[1]=[-hi,-lo];}
 expect(recognize(right)).toBe(true);
 const rotated=structuredClone(v),m=new Matrix4().makeRotationZ(Math.PI/2);
 for(const p of [rotated.first,rotated.second]) {
  const pos=new Vector3(...p.origin).applyMatrix4(m);p.origin=[pos.x,pos.y,pos.z];p.heading+=Math.PI/2;
  p.boxes=p.boxes.map((b:number[][])=>{const a=from(b).applyMatrix4(m);return [[a.min.x,a.max.x],[a.min.y,a.max.y],[a.min.z,a.max.z]];});
 }
 rotated.landing.boxes=rotated.landing.boxes.map((b:number[][])=>{const a=from(b).applyMatrix4(m);return [[a.min.x,a.max.x],[a.min.y,a.max.y],[a.min.z,a.max.z]];});
 expect(recognize(rotated)).toBe(true);
});
test("rejects duplicated treads, nonorthogonal turns, and unstepped flight solids",()=>{
 const dup=structuredClone(v);dup.first.boxes[1]=structuredClone(dup.first.boxes[0]);expect(recognize(dup)).toBe(false);
 const skew=structuredClone(v);skew.second.heading=.9;expect(recognize(skew)).toBe(false);
 const box=structuredClone(v);box.first.boxes=[[[0,.96],[-.5,.5],[.11,.45]]];expect(recognize(box)).toBe(false);
});
