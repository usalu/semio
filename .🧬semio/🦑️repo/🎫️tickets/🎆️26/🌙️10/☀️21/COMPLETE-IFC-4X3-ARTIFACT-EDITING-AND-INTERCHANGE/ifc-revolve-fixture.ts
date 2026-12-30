import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import vectors from "./ifc-revolve-neutral-cases.json";
export async function makeRevolveFixture(id:string):Promise<string>{
 let source=await readFile(vectors.fixture,"utf8");
 if(createHash("sha256").update(source).digest("hex")!==vectors.sha256)throw Error("revolve fixture hash");
 const replace=(before:string,after:string)=>{if(source.split(before).length!==2)throw Error("revolve fixture preimage");source=source.replace(before,after)};
 replace("#7=IFCUNITASSIGNMENT((#6));","#7=IFCUNITASSIGNMENT((#6,#24));");
 replace("#9=IFCLOCALPLACEMENT($,#4);","#9=IFCLOCALPLACEMENT($,#23);");
 replace("#12=IFCRECTANGLEPROFILEDEF(.AREA.,'Wall profile',#11,4.,0.2);","#12=IFCRECTANGLEPROFILEDEF(.AREA.,'Wall profile',#11,1.,2.);");
 let axis="#19",point="-2.,0.,0.",direction="0.,1.,0.",angle=vectors.profile.angle;
 if(id==="zero-axis")direction="0.,0.,0.";
 else if(id==="axis-out-of-plane")direction="0.,0.,1.";
 else if(id==="axis-crosses-profile")point="0.,0.,0.";
 else if(id==="zero-angle")angle="0.";
 else if(id==="full-turn")angle="6.283185307179586";
 else if(id==="over-turn")angle="6.4";
 else if(id==="missing-axis")axis="$";
 else if(id!=="rotated-quarter")throw Error("unknown case");
 replace("#13=IFCEXTRUDEDAREASOLID(#12,#4,#2,3.);","#13=IFCREVOLVEDAREASOLID(#12,#4,"+axis+","+angle+");");
 replace("ENDSEC;\nEND-ISO-10303-21;","#17=IFCCARTESIANPOINT(("+point+"));\n#18=IFCDIRECTION(("+direction+"));\n#19=IFCAXIS1PLACEMENT(#17,#18);\n#21=IFCCARTESIANPOINT((10.,20.,3.));\n#22=IFCDIRECTION((0.,1.,0.));\n#23=IFCAXIS2PLACEMENT3D(#21,#2,#22);\n#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);\nENDSEC;\nEND-ISO-10303-21;");
 return source;
}
