import {expect,test} from 'bun:test';
import {resolve} from 'node:path';
import Ajv from 'ajv/dist/2020';
import cases from './ifc-hollow-height-cases.json';
import schema from './ifc-hollow-height.schema.json';
import {hollowHeightFixture} from './ifc-hollow-height-fixture.ts';
if(process.env.IFC_HOLLOW_HEIGHT_OVERLAY==='1')(await import('./ifc-hollow-height-overlay.ts')).register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const {parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts'));
const {extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts'));
const {inspectExtrusionDepth}=await import(resolve(root,'🧪️prototype/extrusion.ts'));
test('neutral tube dimensions require a positive bore',()=>{expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);expect(cases.thickness).toBeLessThan(cases.radius);});
test('private hollow column exposes only safe height',async()=>{const snapshot=await parseIfc4x3Step(await hollowHeightFixture()),out=await extractIfc4x3Triangles(snapshot),mesh=out.artifact?.find(x=>x.productId===21n);expect(mesh?.entityId).toBe(18n);const target=await inspectExtrusionDepth(snapshot,21n,18n,{});expect(target?.value).toBe(3);expect(target?.hollowColumn?.profile).toBe(17n);expect(target?.roundColumn).toBeUndefined();});
test('invalid bore and shared profile refuse editing',async()=>{
 const source=await hollowHeightFixture();
 for(const row of ['#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.);','#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.2);','#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.3);']){
  const snapshot=await parseIfc4x3Step(source.replace('#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.05);',row));
  expect(await inspectExtrusionDepth(snapshot,21n,18n,{})).toBeUndefined();
 }
 const shared=source.replace('#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);','#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);\n#999=IFCEXTRUDEDAREASOLID(#17,$,#3,1.);');
 expect(await inspectExtrusionDepth(await parseIfc4x3Step(shared),21n,18n,{})).toBeUndefined();
});
test('inspection obeys cancellation',async()=>{
 const controller=new AbortController();controller.abort();
 await expect(inspectExtrusionDepth(await parseIfc4x3Step(await hollowHeightFixture()),21n,18n,{signal:controller.signal})).rejects.toThrow();
});
