import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),source=await Bun.file(resolve(root,"🧪️fixtures/official/csg-primitive.ifc")).text();
const extra="#4000=IFCCARTESIANPOINT((1000.,2000.,3000.));\n#4001=IFCAXIS2PLACEMENT3D(#4000,$,$);\n#4002=IFCREPRESENTATIONMAP(#4001,#1020);\n#4003=IFCBOILERTYPE('2n5ASfQfT84eP9h$zLLJ4A',$,'type',$,$,$,(#4002),$,$,.NOTDEFINED.);\n";
const end=/ENDSEC;\s*END-ISO-10303-21;/;if(!end.test(source))throw Error("fixture end");export const text=source.replace(end,extra+"ENDSEC;\nEND-ISO-10303-21;");

export const booleanText=text.replace("#1021= IFCCSGSOLID(#1022);","#1021= IFCCSGSOLID(#4004);").replace(/ENDSEC;\s*END-ISO-10303-21;/,"#4004=IFCBOOLEANRESULT(.DIFFERENCE.,#1022,#1022);\nENDSEC;\nEND-ISO-10303-21;");
export const reflectedText=text.replace("#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#1021));","#1020= IFCSHAPEREPRESENTATION(#202,'Body','MappedRepresentation',(#4010));").replace(/ENDSEC;\s*END-ISO-10303-21;/,"#4004=IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#1021));\n#4005=IFCREPRESENTATIONMAP(#4001,#4004);\n#4006=IFCDIRECTION((-1.,0.,0.));\n#4007=IFCDIRECTION((0.,1.,0.));\n#4008=IFCDIRECTION((0.,0.,1.));\n#4009=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#4006,#4007,#4000,1.,#4008);\n#4010=IFCMAPPEDITEM(#4005,#4009);\nENDSEC;\nEND-ISO-10303-21;");
