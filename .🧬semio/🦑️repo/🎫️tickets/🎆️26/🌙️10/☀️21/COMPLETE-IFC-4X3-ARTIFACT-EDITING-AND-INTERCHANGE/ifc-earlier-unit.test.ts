import {expect,test} from 'bun:test';
import Ajv from 'ajv/dist/2020';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import cases from './ifc-earlier-unit-cases.json';
import schema from './ifc-earlier-unit-cases.schema.json';
import {resolveQuantityUnit} from './ifc-earlier-unit-resolver.ts';
const dir=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base');
const io=await import(dir+'/🚪️io/🟦️.ts'),reader=await import(dir+'/🧬️schema/📐️geometry/📖️reader/🟦️.ts'),catalog=await import(dir+'/🧬️schema/📚️catalog/🟦️.ts');
const source=await Bun.file(resolve(dir,'🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc')).text();
const graph=(text:string)=>new reader.Ifc2x3GeometryGraph(io.decodeIfc2x3(text).document);
const find=async(text:string,id:number)=>resolveQuantityUnit(graph(text),catalog.ifc2x3AttributeDeclarations,BigInt(id),()=>{},async()=>{});
test('neutral official unit vectors',async()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);expect(createHash('sha256').update(source).digest('hex')).toBe(cases.fixtureSha256);
 for(const c of cases.cases)expect(await find(source,c.quantity)).toEqual({kind:c.kind,unit:BigInt(c.unit),power:c.power,scale10:c.scale10,source:'project'});
});
test('explicit compatible SI unit overrides assignment',async()=>{
 const text=source.replace('#54=IFCQUANTITYLENGTH(\'Depth\',$,$,250.);','#54=IFCQUANTITYLENGTH(\'Depth\',$,#999999,250.);').replace('#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);','#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#999999=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);');
 expect(await find(text,54)).toEqual({kind:'length',unit:999999n,power:1,scale10:0,source:'explicit'});
 expect(await find(text.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#16,#17));'),54)).toEqual({kind:'length',unit:999999n,power:1,scale10:0,source:'explicit'});
});
test('missing, ambiguous and dimension-mismatched units refuse',async()=>{
 for(const text of [source.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#16,#17));'),source.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#15,#16,#17,#999999));').replace('#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);','#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#999999=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);'),source.replace('#54=IFCQUANTITYLENGTH(\'Depth\',$,$,250.);','#54=IFCQUANTITYLENGTH(\'Depth\',$,#16,250.);')])expect(await find(text,54)).toBeUndefined();
});
test('unsupported prefixed area and volume remain unresolved',async()=>{
 expect(await find(source.replace('#16=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);','#16=IFCSIUNIT(*,.AREAUNIT.,.MILLI.,.SQUARE_METRE.);'),55)).toBeUndefined();
 expect(await find(source.replace('#17=IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.);','#17=IFCSIUNIT(*,.VOLUMEUNIT.,.MILLI.,.CUBIC_METRE.);'),53)).toBeUndefined();
});
test('invalid SI name and multiple projects refuse the project default',async()=>{
 expect(await find(source.replace('#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);','#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.SQUARE_METRE.);'),54)).toBeUndefined();
 const project=source.split('\n').find(line=>line.startsWith('#13=IFCPROJECT('))!;
 expect(await find(source.replace(project,project+'\n'+project.replace('#13=','#999999=')),54)).toBeUndefined();
});
test('revision changes and cancellation stop the scan',async()=>{
 let current=true;
 await expect(resolveQuantityUnit(graph(source),catalog.ifc2x3AttributeDeclarations,54n,()=>{if(!current)throw Error('stale')},async()=>{current=false})).rejects.toThrow('stale');
 await expect(resolveQuantityUnit(graph(source),catalog.ifc2x3AttributeDeclarations,54n,()=>{throw Error('aborted')},async()=>{})).rejects.toThrow('aborted');
});
