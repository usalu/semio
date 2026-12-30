import {expect,test} from 'bun:test';
import {resolve} from 'node:path';
import Ajv from 'ajv/dist/2020';
import cases from './ifc-round-radius-cases.json';
import schema from './ifc-round-radius.schema.json';
import {roundRadiusFixture} from './ifc-round-radius-fixture.ts';
if(process.env.IFC_ROUND_RADIUS_OVERLAY==='1')(await import('./ifc-round-radius-overlay.ts')).register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const {parseIfc4x3Step,ifcReal}=await import(resolve(root,'🚪️io/step.ts'));
const {inspectExtrusionDepth,roundDimensionsDiff}=await import(resolve(root,'🧪️prototype/extrusion.ts'));
test('radius transaction vector is language-neutral',()=>{expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);});
test('owned circle exposes radius domain and forms one atomic diff',async()=>{
 const snapshot=await parseIfc4x3Step(await roundRadiusFixture()),target=await inspectExtrusionDepth(snapshot,21n,18n,{});
 expect(target?.roundColumn?.profile).toBe(17n);expect(target?.roundColumn?.radius.value).toBe(.2);
 const diff=roundDimensionsDiff(target!,ifcReal(4),ifcReal(.3));
 expect(diff.entities?.modified?.map((row:any)=>String(row.id))).toEqual(['18','17']);
 expect(roundDimensionsDiff(target!,ifcReal(3),ifcReal(.2)).entities?.modified??[]).toEqual([]);
});

test('radius and height changes are independent and reject invalid values',async()=>{
 const snapshot=await parseIfc4x3Step(await roundRadiusFixture()),target=await inspectExtrusionDepth(snapshot,21n,18n,{});
 expect(roundDimensionsDiff(target!,ifcReal(3),ifcReal(.3)).entities?.modified?.map((row:any)=>String(row.id))).toEqual(['17']);
 expect(roundDimensionsDiff(target!,ifcReal(4),ifcReal(.2)).entities?.modified?.map((row:any)=>String(row.id))).toEqual(['18']);
 expect(()=>roundDimensionsDiff(target!,ifcReal(4),ifcReal(0))).toThrow();expect(()=>roundDimensionsDiff(target!,ifcReal(0),ifcReal(.3))).toThrow();
});
test('shared, hollow, connected and invalid circles do not acquire radius authority',async()=>{
 const base=await roundRadiusFixture(),append=(s:string)=>base.replace('ENDSEC;\nEND-ISO-10303-21;',s+'\nENDSEC;\nEND-ISO-10303-21;');
 const variants=[append('#999=IFCEXTRUDEDAREASOLID(#17,$,#3,1.);'),base.replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.05);'),base.replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.);'),append("#999=IFCRELCONNECTSELEMENTS('0PPPPPPPPPPPPPPPPPPPPP',$,$,$,$,#21,#107);")];
 for(const input of variants){expect(input).not.toBe(base);expect(await inspectExtrusionDepth(await parseIfc4x3Step(input),21n,18n,{})).toBeUndefined();}
});
