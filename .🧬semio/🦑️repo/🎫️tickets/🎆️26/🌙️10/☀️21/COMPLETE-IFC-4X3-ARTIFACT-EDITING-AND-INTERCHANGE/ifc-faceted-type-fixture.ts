import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
export const text=await Bun.file(resolve(root,"🧪️fixtures/official/basin-faceted-brep.ifc")).text();

export function reflected():string {const before="#1155= IFCSHAPEREPRESENTATION(#5,'Body','SolidModel',(#1152));",after="#1155= IFCSHAPEREPRESENTATION(#5,'Body','MappedRepresentation',(#4005));";if(text.split(before).length!==2)throw Error("fixture anchor");const extra="#4000=IFCSHAPEREPRESENTATION(#5,'Body','SolidModel',(#1152));\n#4001=IFCREPRESENTATIONMAP(#1154,#4000);\n#4002=IFCDIRECTION((-1.,0.,0.));\n#4003=IFCDIRECTION((0.,1.,0.));\n#4004=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#4002,#4003,#2,1.,#209);\n#4005=IFCMAPPEDITEM(#4001,#4004);\n";return text.replace(before,after).replace(/ENDSEC;\s*END-ISO-10303-21;/,extra+"ENDSEC;\nEND-ISO-10303-21;");}
