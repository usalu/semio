import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { Box3 } from "three";
for(const name of ["corner-football","hillside-badminton","street-court"]) {
  const id=name+"-house";
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json", "utf8")).asset;
  const state=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:50}});
  const body=asset.volumes[50].body.filter(s=>/pitch-line|roof-turf|badminton|roof-court|court-surface|court-mark|goal|court-hoop|volley|basket|net-post|net-centre|tennis|net-top|net-base|shuttle|court-floor|roof-paving/.test(s.id)||s.material==="court-surface");
  const worlds=worldSolids({...asset,volumes:{...asset.volumes,50:{...asset.volumes[50],body}}},state.bones,50,"body");
  console.log(name,body.length);
  for(const s of worlds.filter(s=>!s.id.includes("strand")).slice(0,15)){
    const a=new Box3().setFromArray(s.positions);
    console.log(s.id,a.min.toArray().map(x=>x.toFixed(3)).join(","),a.max.toArray().map(x=>x.toFixed(3)).join(","));
  }
}
