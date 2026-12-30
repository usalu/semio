/** 📐 Constructs one neutral straight sectioned solid in the repository's native IFC4.3 example. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import vector from "./ifc-straight-sectioned-solid.json";

export const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
export async function makeStraightSectionedSolid(){
  const source=await readFile(resolve(root,"📚️examples/🎬️demo/🏗️.ifc"),"utf8");
  const coordinates=(values:number[])=>values.map(value=>value+".").join(",");
  const closed=[...vector.profile,vector.profile[0]!];
  const body=[
    "#13=IFCSECTIONEDSOLIDHORIZONTAL(#34,(#31,#31),(#37,#38));",
    "#14=IFCSHAPEREPRESENTATION(#5,'Body','AdvancedSweptSolid',(#13));",
    "#30=IFCINDEXEDPOLYCURVE(#39,$,.F.);",
    "#31=IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,'Straight section',#30);",
    "#32=IFCCARTESIANPOINT(("+coordinates(vector.start)+"));",
    "#33=IFCCARTESIANPOINT(("+coordinates(vector.end)+"));",
    "#34=IFCPOLYLINE((#32,#33));",
    "#35=IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE("+vector.stations[0]+".),$,$,$,#34);",
    "#36=IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE("+vector.stations[1]+".),$,$,$,#34);",
    "#37=IFCAXIS2PLACEMENTLINEAR(#35,$,$);",
    "#38=IFCAXIS2PLACEMENTLINEAR(#36,$,$);",
    "#39=IFCCARTESIANPOINTLIST2D(("+closed.map(row=>"("+coordinates(row)+")").join(",")+"),$);",
  ].join("\n");
  const original=/#13=IFCEXTRUDEDAREASOLID[^\n]*\n#14=IFCSHAPEREPRESENTATION[^\n]*/u;
  assert.match(source,original);
  return source.replace(original,()=>body);
}

/** 🧬 Adds a native representation map for the same authored section. */
export async function makeStraightSectionedType(){
  const source=await makeStraightSectionedSolid();
  return source.replace("ENDSEC;\nEND-ISO-10303-21;",
    "#50=IFCREPRESENTATIONMAP(#4,#14);\n#51=IFCWALLTYPE('0CCCCCCCCCCCCCCCCCCCCC',$,'Straight type',$,$,$,(#50),$,$,.NOTDEFINED.);\nENDSEC;\nEND-ISO-10303-21;");
}
