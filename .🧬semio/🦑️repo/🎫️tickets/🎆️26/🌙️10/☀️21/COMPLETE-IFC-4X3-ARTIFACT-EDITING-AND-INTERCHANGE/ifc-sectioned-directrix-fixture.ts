/** 🛤️ Constructs equivalent native directrix encodings for one sectioned IFC solid. */
import assert from "node:assert/strict";
import {makeStraightSectionedSolid} from "./ifc-straight-sectioned-solid-fixture.ts";
import vector from "./ifc-sectioned-directrix.json";

const marker="ENDSEC;\nEND-ISO-10303-21;";
const original="#34=IFCPOLYLINE((#32,#33));";
const coordinates=(row:readonly number[])=>row.map(value=>Number.isInteger(value)?value+".":String(value)).join(",");
const records=[...vector.vertices.map((row,i)=>"#"+(40+i)+"=IFCCARTESIANPOINT(("+coordinates(row)+"));"),marker].join("\n");

export async function straightBaseline():Promise<string> {
  const base=await makeStraightSectionedSolid();
  assert.ok(base.includes(original)&&base.includes(marker));
  return base.replace(original,"#34=IFCPOLYLINE((#40,#43));").replace(marker,records);
}

export function indexed(source:string,order:readonly number[],segments="$"){
  const points=order.map(i=>"("+coordinates(vector.vertices[i-1]!)+")").join(",");
  return source.replace("#34=IFCPOLYLINE((#40,#43));","#34=IFCINDEXEDPOLYCURVE(#44,"+segments+",.F.);")
    .replace(marker,"#44=IFCCARTESIANPOINTLIST3D(("+points+"),$);\n"+marker);
}

