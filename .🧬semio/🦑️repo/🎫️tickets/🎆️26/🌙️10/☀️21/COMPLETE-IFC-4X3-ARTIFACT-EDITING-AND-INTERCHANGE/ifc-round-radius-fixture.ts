import {roundColumnFixture} from './ifc-round-column-fixture.ts';
export async function roundRadiusFixture():Promise<string>{
 const original=await roundColumnFixture();
 const records="#100=IFCCARTESIANPOINT((4.,0.,0.));\n#101=IFCAXIS2PLACEMENT3D(#100,$,$);\n#102=IFCLOCALPLACEMENT(#10,#101);\n#103=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.3);\n#104=IFCEXTRUDEDAREASOLID(#103,$,#3,2.);\n#105=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#104));\n#106=IFCPRODUCTDEFINITIONSHAPE($,$,(#105));\n#107=IFCCOLUMN('0NNNNNNNNNNNNNNNNNNNNN',$,'Neighbor',$,$,#102,#106,$,.NOTDEFINED.);\n";
 const result=original.replace('(#21),#14);','(#21,#107),#14);').replace(/ENDSEC;\s*END-ISO-10303-21;/,records+'ENDSEC;\nEND-ISO-10303-21;');
 if(result===original||!result.includes('(#21,#107),#14);'))throw Error('round fixture anchors changed');
 return result;
}
