import {readFile} from 'node:fs/promises';
export async function roundColumnFixture():Promise<string>{
 const original=await readFile(new URL('./ifc-prism-rotated-storey.ifc',import.meta.url),'utf8');
 const text=original.replace('#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,3.);','#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);').replace('#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,0.25);','#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);').replace('#21=IFCSLAB(', '#21=IFCCOLUMN(');
 if(text===original||!text.includes('#17=IFCCIRCLEPROFILEDEF')||!text.includes('#21=IFCCOLUMN('))throw Error('round fixture anchors changed');
 return text;
}
