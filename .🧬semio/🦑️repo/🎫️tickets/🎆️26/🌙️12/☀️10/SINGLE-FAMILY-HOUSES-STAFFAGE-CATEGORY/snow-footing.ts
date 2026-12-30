import {readFileSync} from "node:fs";
import {Box3} from "three";
import {evaluate} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {worldSolids} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import {sceneOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";
import {outdoorActivity,withHouseContext} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";
for(const [id] of fixture.sites) {
  const scale=Number(process.argv[3]??50);
  const asset=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json","utf8")).asset;
  const snowM=Number(process.argv[2]??0.12);
  const model=withHouseContext(asset,1,outdoorActivity(1,12,{snowM,rainShare:0}),"snow",undefined,snowM);
  const state=evaluate(model,{kind:"pose",pose:model.presentation.defaultPose},{kind:"scale",scale:{denominator:scale}});
  const worlds=worldSolids(model,state.bones,scale,"body");
  const scene=sceneOf(worlds.filter(w=>!w.id.startsWith("visitor-")));
  if(id==="hillside-badminton-house") {
    for(const [x,z] of [[2,-11.51],[2,-11.49],[4.49,-9],[4.51,-9],[2,-2],[2,0],[-2,0]])console.log(x,z,JSON.stringify(scene.column(x,z).map(s=>[s.solid.id,s.to]).filter(a=>a[0].includes("soffit")||a[0].includes("paving")||a[0].includes("step")||a[0].includes("ramp"))));
  }
  const cover=new Map<string,number>();
  for(let x=-21.37;x<22;x++)for(let z=-20.37;z<21;z++) {
    const stack=scene.column(x,z);
    for(const layer of stack) {
      if(!layer.solid.id.startsWith("snow-") || !/paving|path|terrace|entrance|court|walk|step|front-lawn/.test(layer.solid.id))continue;
      const roof=stack.find(piece=>piece.from>layer.to+1.6&&/soffit|roof|slab|deck/.test(piece.solid.id));
      if(roof&&!cover.has(layer.solid.id))console.log("sample",id,x,z,layer.solid.id,roof.solid.id,roof.from);
      if(roof)cover.set(layer.solid.id,(cover.get(layer.solid.id)??0)+1);
    }
  }
  console.log("cover",id,JSON.stringify([...cover]));
  const shoes=worlds.filter(w=>w.id.startsWith("visitor-shoe-"));
  const checks=shoes.map(s=>{
    const foot=new Box3().setFromArray(s.positions).min.y;
    const shoe=model.volumes[scale].body.find(k=>k.id===s.id);
    const contacts=[shoe.p0,shoe.p1].map(([x,,z])=>scene.column(x,z).sort((a,b)=>b.to-a.to).slice(0,3).map(h=>[h.solid.id,+h.to.toFixed(3)]));
    return {sole:+foot.toFixed(3),contacts};
  });
  console.log(JSON.stringify({id,checks}));
}
