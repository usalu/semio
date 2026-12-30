import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { sceneOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";
import { getHouseSite, houseViewVector } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { withHouseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { withHouseLandscape } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

const selected = process.argv.slice(2);
for(const [id] of fixture.sites){
  if(selected.length && !selected.some(a=>id.startsWith(a)))continue;
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json", "utf8")).asset;
  const site=getHouseSite(id), [fx,fz]=houseViewVector(site);
  const a = Math.abs(fx)>0.5?0:2, b=2-a;
  const state=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:50}});
  const body=asset.volumes[50].body.filter(s=>/terrace|balcony|verand|loggia|deck|pool|plank|paving|porch|garden|patio/.test(s.id)||s.material.includes("glass"));
  const worlds=worldSolids({...asset,volumes:{...asset.volumes,50:{...asset.volumes[50],body}}},state.bones,50,"body");
  const lines=[];
  for(const s of worlds){
    const lo=[Infinity,Infinity,Infinity], hi=[-Infinity,-Infinity,-Infinity];
    s.positions.forEach((v,i)=>{lo[i%3]=Math.min(lo[i%3],v);hi[i%3]=Math.max(hi[i%3],v)});
    const dims=lo.map((v,i)=>hi[i]-v), glazed=s.material.includes("glass");
    if(glazed ? dims[a]>.2 || dims[b]<.75 || dims[1]<1.25 : dims[1]>.55 || dims[a]<.95 || dims[b]<.95)continue;
    lines.push([fx*(lo[0]+hi[0])/2+fz*(lo[2]+hi[2])/2,s.id+" "+lo.map((v,i)=>[v.toFixed(2),hi[i].toFixed(2)].join("/")).join(" ")]);
  }
  console.log(id,fx.toFixed(0),fz.toFixed(0),lines.sort((u,v)=>v[0]-u[0]).slice(0,12).map(l=>l[1]).join("\n"));
}
