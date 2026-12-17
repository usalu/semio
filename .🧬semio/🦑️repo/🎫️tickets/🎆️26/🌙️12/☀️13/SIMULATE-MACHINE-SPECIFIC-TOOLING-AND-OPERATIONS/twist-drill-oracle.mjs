import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, Vector3, CylinderGeometry } from "three";
const f=JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/twist-drill.json", "utf8"));
const {radius,pointAngle}=f.tool;
const point=radius/Math.tan(pointAngle/2);
const vector=(x,y,z)=>new Vector3(x,y,z);
function solid(radiusTop,radiusBottom,height,z){
  const g=new CylinderGeometry(radiusTop,radiusBottom,height,8192);
  g.rotateX(Math.PI/2);
  g.translate(0,0,z);
  return g;
}
function volume(g){
  const p=g.attributes.position, i=g.index;
  let v=0;
  for(let n=0;n<i.count;n+=3){
    const a=vector(0,0,0).fromBufferAttribute(p,i.getX(n));
    const b=vector(0,0,0).fromBufferAttribute(p,i.getX(n+1));
    const c=vector(0,0,0).fromBufferAttribute(p,i.getX(n+2));
    v+=a.dot(b.cross(c))/6;
  }
  g.dispose();
  return Math.abs(v);
}
const near=(x,y,tolerance=1e-8)=>assert(Math.abs(x-y)<tolerance, x+" vs "+y);
for(const row of f.tests){
  const blank=new Box3(...row.stock.map(p=>vector(...p)));
  const thickness=blank.max.z-blank.min.z;
  const depth=row.stop.through?thickness:row.stop.boreDepth;
  const shoulder=blank.max.z-depth-(row.stop.clearance??0);
  const tip=solid(radius,0,point,shoulder-point/2);
  tip.computeBoundingBox();
  near(tip.boundingBox.max.z,row.expected.shoulderZ);
  near(tip.boundingBox.min.z,row.expected.tipZ);
  near(point,row.expected.pointLength);
  near(blank.max.z-tip.boundingBox.min.z,row.expected.feed);
  const cylinder=solid(radius,radius,depth,blank.max.z-depth/2);
  const cut=volume(cylinder)+(row.stop.through?0:volume(tip));
  if(row.stop.through)tip.dispose();
  near(cut,row.expected.removedVolume,row.expected.removedVolume*1e-5);
}
console.log("Three.js confirms distinct full-breakthrough and conical blind-hole envelopes");
