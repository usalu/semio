import { test, expect } from "bun:test";
import { Matrix3, Vector3 } from "three";
import { OBB } from "three/examples/jsm/math/OBB.js";
import { houseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

function bounds(panel, pad=0){
  const vertices=panel.vertices.map(v=>new Vector3(...v));
  const centre=vertices[0].clone().lerp(vertices[6],0.5);
  const x=vertices[3].clone().sub(vertices[0]);
  const z=vertices[1].clone().sub(vertices[0]);
  const y=vertices[0].clone().sub(vertices[4]);
  const half=new Vector3(x.length(),y.length(),z.length()).multiplyScalar(0.5).addScalar(pad);
  x.normalize();y.normalize();z.normalize();
  return new OBB(centre,half,new Matrix3().set(x.x,y.x,z.x,x.y,y.y,z.y,x.z,y.z,z.z));
}

for(const [id,form] of fixture.sites)if(form)test(id,()=>{
  const {solids}=houseContext({id},7);
  const panels=solids.filter(s=>s.id.startsWith("pv-"+form+"-"));
  const mast=solids.find(s=>s.id==="solar-mast");
  let separation=Infinity;
  for(const [i,panel] of panels.entries()){
    const support=solids.find(s=>s.id==="mount-"+panel.id);
    expect(support).toBeDefined();
    if(mast)expect(support.p0).toEqual(mast.p1);
    const tip=new Vector3(...support.p1);
    expect(bounds(panel).clampPoint(tip,new Vector3()).distanceTo(tip)).toBeLessThan(support.r1);
    for(const other of panels.slice(0,i)){
      const a=bounds(panel,fixture.minimumPanelSeparationM/2), b=bounds(other,fixture.minimumPanelSeparationM/2);
      expect(a.intersectsOBB(b),panel.id+" / "+other.id).toBeFalse();
      let lo=0,hi=0.8;
      for(let j=0;j<20;j++){
        const d=(lo+hi)/2;
        if(bounds(panel,d/2).intersectsOBB(bounds(other,d/2)))hi=d;else lo=d;
      }
      separation=Math.min(separation,lo);
    }
  }
  console.log(form,"symmetric OBB total inflation",separation.toFixed(5));
});
