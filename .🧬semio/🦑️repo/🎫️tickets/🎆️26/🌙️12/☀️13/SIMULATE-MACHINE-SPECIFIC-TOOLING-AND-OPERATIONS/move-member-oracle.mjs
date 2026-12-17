import assert from "node:assert/strict";
import {Box3,Ray,Vector3} from "three";
const fixture=await Bun.file("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/move-member.json").json();
const v=point=>new Vector3(...point), box=([lo,hi])=>new Box3(v(lo),v(hi));
const source=box(fixture.source);
for(const row of fixture.tests){
  const offset=v(row.offset), direction=offset.clone().normalize(), length=offset.length();
  const origin=source.getCenter(new Vector3()), half=source.getSize(new Vector3()).multiplyScalar(0.5);
  const ray=new Ray(origin,direction);
  const accepts=length>0 && row.occupied.every(obstacle=>{
    const expanded=box(obstacle);
    expanded.min.sub(half).addScalar(1e-9);
    expanded.max.add(half).addScalar(-1e-9);
    if(expanded.containsPoint(origin))return false;
    const hit=ray.intersectBox(expanded,new Vector3());
    return !hit || origin.distanceTo(hit)>=length;
  });
  assert.equal(accepts,row.ends!==null,row.id);
  if(accepts){
    const moved=source.clone().translate(offset);
    assert(moved.min.distanceTo(v(row.ends[0]))<1e-12,row.id);
    assert(moved.max.distanceTo(v(row.ends[1]))<1e-12,row.id);
  }
}
console.log("Three.js confirms swept member travel and face contact");
