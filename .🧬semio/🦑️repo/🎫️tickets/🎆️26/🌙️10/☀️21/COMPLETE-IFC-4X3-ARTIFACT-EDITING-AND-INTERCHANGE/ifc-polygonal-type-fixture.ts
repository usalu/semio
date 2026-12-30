import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const source=await Bun.file(resolve(root,"🧪️fixtures/official/polygonal-face-tessellation.ifc")).text();
const extra="#4000=IFCCARTESIANPOINT((1000.,2000.,3000.));\n#4001=IFCAXIS2PLACEMENT3D(#4000,$,$);\n#4002=IFCREPRESENTATIONMAP(#4001,#28);\n#4003=IFCBOILERTYPE('2n5ASfQfT84eP9h$zLLJ4A',$,'type',$,$,$,(#4002),$,$,.NOTDEFINED.);\n";
export const text=source.replace(/ENDSEC;\s*END-ISO-10303-21;/,extra+"ENDSEC;\nEND-ISO-10303-21;");
