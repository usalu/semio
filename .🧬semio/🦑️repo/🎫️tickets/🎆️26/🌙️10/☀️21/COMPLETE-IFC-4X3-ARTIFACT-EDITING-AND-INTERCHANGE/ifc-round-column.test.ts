import {expect,test} from 'bun:test';
import {resolve} from 'node:path';
import {roundColumnFixture} from './ifc-round-column-fixture.ts';
import Ajv from 'ajv/dist/2020';
import schema from './ifc-round-column.schema.json';
import cases from './ifc-round-column-cases.json';
if(process.env.IFC_ROUND_COLUMN_OVERLAY==='1')(await import('./ifc-round-column-overlay.ts')).register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const {parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts'));
const {extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts'));
const {inspectExtrusionDepth,validRoundColumnPreview}=await import(resolve(root,'🧪️prototype/extrusion.ts'));
test('private round column exposes its independently owned height',async()=>{
 const snapshot=await parseIfc4x3Step(await roundColumnFixture()),out=await extractIfc4x3Triangles(snapshot),mesh=out.artifact?.find(x=>x.productId===21n);
 expect(mesh?.entityId).toBe(18n);const target=await inspectExtrusionDepth(snapshot,21n,18n,{});expect(target?.value).toBe(3);expect(target?.roundColumn?.profile).toBe(17n);
});

test('round preview proof refuses invalid, collapsed and excessive triangles',async()=>{
 const snapshot=await parseIfc4x3Step(await roundColumnFixture()),out=await extractIfc4x3Triangles(snapshot),mesh=out.artifact?.find(x=>x.productId===21n)!;
 expect(validRoundColumnPreview(mesh)).toBe(true);
 expect(validRoundColumnPreview({...mesh,indices:[0,0,0]})).toBe(false);
 expect(validRoundColumnPreview({...mesh,positions:mesh.positions.map(()=>[0,0,0])})).toBe(false);
 expect(validRoundColumnPreview({...mesh,indices:[...mesh.indices.slice(0,-1),999999]})).toBe(false);
 expect(validRoundColumnPreview({...mesh,indices:Array(20001).fill(0)})).toBe(false);
});
test('shared, hollow, invalid, tilted and connected columns refuse height editing',async()=>{
 const base=await roundColumnFixture(),append=(s:string)=>base.replace('ENDSEC;\nEND-ISO-10303-21;',s+'\nENDSEC;\nEND-ISO-10303-21;');
 const variants=[
 append('#999=IFCEXTRUDEDAREASOLID(#17,$,#3,1.);'),
 append("#999=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#18));"),
 base.replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.05);'),
 base.replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.);'),
 base.replace('#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);','#18=IFCEXTRUDEDAREASOLID(#17,$,#3,0.);'),
 base.replace('#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);','#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);'),
 append("#999=IFCRELCONNECTSELEMENTS('0NNNNNNNNNNNNNNNNNNNNN',$,$,$,$,#21,#21);")
 ];
 for(const text of variants){expect(text).not.toBe(base);const snapshot=await parseIfc4x3Step(text);expect(await inspectExtrusionDepth(snapshot,21n,18n,{})).toBeUndefined();}
});
test('ownership proof honors cancellation',async()=>{const snapshot=await parseIfc4x3Step(await roundColumnFixture()),c=new AbortController();c.abort();await expect(inspectExtrusionDepth(snapshot,21n,18n,{signal:c.signal})).rejects.toThrow();});

test('neutral dimension and volume-ratio vector',()=>{expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);expect(cases.editedHeight/cases.initialHeight).toBe(cases.expectedVolumeRatio);});
