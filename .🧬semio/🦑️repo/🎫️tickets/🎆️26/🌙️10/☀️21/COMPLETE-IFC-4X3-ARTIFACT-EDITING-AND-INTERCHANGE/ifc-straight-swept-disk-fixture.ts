import assert from "node:assert/strict";
import {text as base} from "./ifc-csg-type-fixture.ts";

export function sweptDiskFixture(inner=false,axes:"vertical"|"oblique"="oblique"):string {
  const end=axes==="vertical"?"0.,0.,5000.":"3000.,4000.,0.";
  const root="#1021= IFCCSGSOLID(#1022);";
  const shape="#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#1021));";
  assert.ok(base.includes(root)&&base.includes(shape));
  const content=base
    .replace(root,`#1021=IFCSWEPTDISKSOLID(#4012,500.,${inner?"250.":"$"},$,$);`)
    .replace(shape,"#1020=IFCSHAPEREPRESENTATION(#202,'Body','AdvancedSweptSolid',(#1021));")
    .replace("IFCBOILERTYPE","IFCPIPESEGMENTTYPE").replace(",$,$,.NOTDEFINED.);\nENDSEC;",",$,$,.RIGIDSEGMENT.);\nENDSEC;");
  const points=`#4010=IFCCARTESIANPOINT((0.,0.,0.));\n#4011=IFCCARTESIANPOINT((${end}));\n#4012=IFCPOLYLINE((#4010,#4011));\n`;
  return content.replace(/ENDSEC;\s*END-ISO-10303-21;/,points+"ENDSEC;\nEND-ISO-10303-21;\n");
}
