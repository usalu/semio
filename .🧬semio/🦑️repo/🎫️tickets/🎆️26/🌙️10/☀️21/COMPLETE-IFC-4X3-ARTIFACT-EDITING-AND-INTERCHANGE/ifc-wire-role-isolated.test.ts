/** 🧪 Metamorphic source role checks without rounded decimal admission. */
import {expect,test} from 'bun:test';import Ajv from 'ajv';import schema from './ifc-wire-role-cases.schema.json';import {Vector3} from 'three';
import {parseIfc4x3Step} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts';
import {extractIfc4x3Triangles} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts';
import {inspectRoleWire} from './ifc-wire-role.ts';import cases from './ifc-wire-role-cases.json';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('renumbered and lexically changed original with same owned roles yields source IDs',async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const raw=await Bun.file(file).text(),changed=raw.replace(/#(\d+)/gu,(_,n)=>'#'+(Number(n)+cases.renumberBy)).replace('BuildingElementProxy','Renamed proxy').replace('0.00001','1.0E-5').replace('#1146=', '/* harmless */ #1146=').replace('#1184= IFCLOCALPLACEMENT',"#9999= IFCPROPERTYSINGLEVALUE('Meta',$,IFCLENGTHMEASURE(1.0),$);\r\n#1184= IFCLOCALPLACEMENT");
 const native=await extractIfc4x3Triangles(await parseIfc4x3Step(changed)),signal=new AbortController().signal,r=await inspectRoleWire(changed,1181n,native.diagnostics,{signal,checkCurrent:()=>{}});
 expect(r.itemId).toBe(1180n);expect(r.segments.map(x=>Number(x.edgeId))).toEqual(cases.edges.map(x=>x+1000));expect(r.segments.map(x=>Number(x.faceId))).toEqual(cases.faces.map(x=>x+1000));expect(r.segments.map(x=>Number(x.surfaceId))).toEqual(cases.surfaces.map(x=>x+1000));expect(r.lines).toHaveLength(4);for(const line of r.lines)expect(new Vector3(...line[0]).distanceTo(new Vector3(...line[1]))).toBe(1);expect(r.diagnostics).toBe(native.diagnostics);
 for(const source of [changed.replace('0.5,-0.5,0.0','0.50000000000000001,-0.5,0.0'),changed.replace('#1049,.T.','#1053,.T.'),changed.replace('.LENGTHUNIT.,$,.METRE.', '.LENGTHUNIT.,.MILLI.,.METRE.')]){expect(source).not.toBe(changed);await expect(inspectRoleWire(source,1181n,native.diagnostics,{signal,checkCurrent:()=>{}})).rejects.toThrow();}
 await expect(inspectRoleWire(changed,1181n,[],{signal,checkCurrent:()=>{}})).rejects.toThrow();await expect(inspectRoleWire(changed,1182n,native.diagnostics,{signal,checkCurrent:()=>{}})).rejects.toThrow();const abort=new AbortController();await expect(inspectRoleWire(changed,1181n,native.diagnostics,{signal:abort.signal,checkCurrent:()=>{},progress:()=>abort.abort()})).rejects.toThrow();let current=true;await expect(inspectRoleWire(changed,1181n,native.diagnostics,{signal,checkCurrent:()=>{if(!current)throw Error('stale')},progress:()=>{current=false}})).rejects.toThrow('stale');
});

test('nonlinear 64-bit ID mapping retains independent edge identity',async()=>{const raw=await Bun.file(file).text(),base=9007199254740993n,map=(n:bigint)=>base+n*37n,changed=raw.replace(/#(\d+)/gu,(_,n)=>'#'+map(BigInt(n)));const native=await extractIfc4x3Triangles(await parseIfc4x3Step(changed));const result=await inspectRoleWire(changed,map(181n),native.diagnostics,{signal:new AbortController().signal,checkCurrent:()=>{}});expect(result.itemId).toBe(map(180n));expect(result.segments.map(x=>x.edgeId)).toEqual([49n,61n,57n,53n].map(map));});

export type IsolatedWireRoleFile="ifc-wire-role-isolated.test.ts";
