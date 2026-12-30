/** 📏 Constructs native parameterized sections and their independently specified stations. */
import assert from "node:assert/strict";
import {makeStraightSectionedSolid} from "./ifc-straight-sectioned-solid-fixture.ts";
import vector from "./ifc-rectangular-sectioned-solid.json";

export async function makeRectangularSectionedSolid():Promise<string> {
  const base=await makeStraightSectionedSolid();
  const number=(value:number)=>Number.isInteger(value)?value+".":String(value);
  const marker="ENDSEC;\nEND-ISO-10303-21;";
  const record=/#13=IFCSECTIONEDSOLIDHORIZONTAL[^\n]+/u;
  assert.match(base,record);
  assert.ok(base.includes(marker));
  const profiles=vector.dimensions.map(([width,height],i)=>
    "#"+(60+i)+"=IFCRECTANGLEPROFILEDEF(.AREA.,$,"+(i===1?"#67":"$")+","+number(width!)+","+number(height!)+");");
  const stations=vector.stations.flatMap((station,i)=>[
    "#"+(70+i)+"=IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE("+number(station)+"),$,$,$,#34);",
    "#"+(80+i)+"=IFCAXIS2PLACEMENTLINEAR(#"+(70+i)+",$,$);",
  ]);
  const [x,y]=vector.centers[1]!;
  return base.replace(record,"#13=IFCSECTIONEDSOLIDHORIZONTAL(#34,(#60,#61,#62),(#80,#81,#82));")
    .replace(marker,[...profiles,"#66=IFCCARTESIANPOINT(("+number(x!)+","+number(y!)+"));","#67=IFCAXIS2PLACEMENT2D(#66,$);",...stations,marker].join("\n"));
}
