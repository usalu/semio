import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const source=await Bun.file(resolve(root,"🧪️fixtures/official/column-extruded-solid.ifc")).text();
const before="#207= IFCCOLUMNTYPE('3qJDCKcPj1tgEHrIL1MUed',#56,'IPE200',$,$,$,$,$,$,.COLUMN.);",after="#207= IFCCOLUMNTYPE('3qJDCKcPj1tgEHrIL1MUed',#56,'IPE200',$,$,$,(#4002),$,$,.COLUMN.);";
if(source.split(before).length!==2)throw Error("fixture type anchor");
const extra="#4000=IFCCARTESIANPOINT((1000.,2000.,3000.));\n#4001=IFCAXIS2PLACEMENT3D(#4000,$,$);\n#4002=IFCREPRESENTATIONMAP(#4001,#223);\n";
export const text=source.replace(before,after).replace(/ENDSEC;\s*END-ISO-10303-21;/,extra+"ENDSEC;\nEND-ISO-10303-21;");

const rectangle=await Bun.file(resolve(root,"🧪️fixtures/official/extruded-solid.ifc")).text();
const rectExtra="#4000=IFCCARTESIANPOINT((1000.,2000.,3000.));\n#4001=IFCAXIS2PLACEMENT3D(#4000,$,$);\n#4002=IFCREPRESENTATIONMAP(#4001,#1020);\n#4003=IFCBOILERTYPE('2n5ASfQfT84eP9h$zLLJ4A',$,'type',$,$,$,(#4002),$,$,.NOTDEFINED.);\n";
export const rectangleText=rectangle.replace(/ENDSEC;\s*END-ISO-10303-21;/,rectExtra+"ENDSEC;\nEND-ISO-10303-21;");
