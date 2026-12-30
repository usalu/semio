import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import Ajv from 'ajv';
if(process.env.IFC_ROUND_CREATE_OVERLAY==='1')(await import('./ifc-round-create-overlay.ts')).register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const author=resolve(root,'🧬️schema/🏗️authoring');
const {parseIfc4x3Step,ifcNumber}=await import(resolve(root,'🚪️io/step.ts'));
const {createIfc4x3WallDiff,insertIfc4x3WallSteps}=await import(resolve(author,'wall.ts'));
const {applyIfcDiff,inverseIfcDiff}=await import(resolve(root,'🧬️schema/🔺️diff/🟦️.ts'));
const {drainIfcIoSteps,runIfcIoSteps}=await import(resolve(root,'🚪️io/control.ts'));
const {extractIfc4x3Triangles}=await import(resolve(root,'🚪️io/geometry.ts'));
const {validateIfc4x3Express}=await import(resolve(root,'🧬️schema/⚖️validation/population.ts'));
const {inspectExtrusionDepth}=await import(resolve(root,'🧪️prototype/extrusion.ts'));
const wall=JSON.parse(await readFile(resolve(author,'wall-cases.json'),'utf8'));
const schemaOriginal=await readFile(resolve(author,'wall.schema.json'),'utf8');
const schema=JSON.parse(process.env.IFC_ROUND_CREATE_OVERLAY==='1'?(await import('./ifc-round-create-overlay.ts')).schemaSource(schemaOriginal):schemaOriginal);
test('closed neutral schema supports explicit radius and retains rectangle contract',()=>{
 const validate=new Ajv().compile(schema),{length,thickness,...rest}=wall;
 expect(validate({...rest,kind:'round-column',radius:.2})).toBe(true);
 expect(validate({...rest,kind:'round-column',radius:0})).toBe(false);
 expect(validate({...rest,kind:'round-column',radius:.2,length:4})).toBe(false);
 expect(validate(wall)).toBe(true);
});
test('blank creates a private circular column and one reversible diff',async()=>{
 const blank=await parseIfc4x3Step(await readFile(resolve(root,'✏️editor/blank.ifc'),'utf8'));
 const {length,thickness,...rest}=wall,input={...rest,firstId:1n,kind:'round-column',radius:.2,position:{x:1,y:2}};
 const diff=createIfc4x3WallDiff(blank,input),snapshot=applyIfcDiff(blank,diff);
 expect(snapshot.entities.filter(x=>x.name==='IFCCOLUMN')).toHaveLength(1);
 expect(snapshot.entities.filter(x=>x.name==='IFCCIRCLEPROFILEDEF')).toHaveLength(1);
 expect(snapshot.entities.some(x=>x.name==='IFCRECTANGLEPROFILEDEF')).toBe(false);
 const solid=snapshot.entities.find(x=>x.name==='IFCEXTRUDEDAREASOLID')!;expect(solid.args[1]?.kind).toBe('unset');
 const validation=await validateIfc4x3Express(snapshot);expect([validation.complete,validation.valid,validation.diagnostics.length]).toEqual([true,true,0]);
 const mesh=(await extractIfc4x3Triangles(snapshot)).artifact!;expect(mesh).toHaveLength(1);
 const product=snapshot.entities.find(x=>x.name==='IFCCOLUMN')!;const inspect=await inspectExtrusionDepth(snapshot,product.id,solid.id,{});expect(inspect?.roundColumn?.radius.value).toBe(.2);expect(inspect?.value).toBe(3);
 expect(applyIfcDiff(snapshot,inverseIfcDiff(blank,diff))).toEqual(blank);
});

test('existing chosen millimetre storey receives an exclusive converted circle and reversible diff',async()=>{
 const source=await readFile(new URL('./ifc-prism-rotated-storey.ifc',import.meta.url),'utf8'),mm=source.replace('#5=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);','#5=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);');expect(mm).not.toBe(source);
 const original=await parseIfc4x3Step(mm),input={kind:'round-column',name:'Round',radius:.2,height:3,position:{x:1,y:2},storeyId:14n,guid:'0JJJJJJJJJJJJJJJJJJJJJ',containmentGuid:'0KKKKKKKKKKKKKKKKKKKKK'},step=insertIfc4x3WallSteps(original,input);
 input.radius=.8;input.position.x=9;
 const diff=drainIfcIoSteps(step),snapshot=applyIfcDiff(original,diff),profile=diff.entities!.added!.find(x=>x.entity.name==='IFCCIRCLEPROFILEDEF')!.entity,solid=diff.entities!.added!.find(x=>x.entity.name==='IFCEXTRUDEDAREASOLID')!.entity,product=diff.entities!.added!.find(x=>x.entity.name==='IFCCOLUMN')!.entity;
 expect(ifcNumber(profile.args[3])).toBe(200);expect(ifcNumber(solid.args[3])).toBe(3000);expect(solid.args[1]?.kind).toBe('unset');expect(product.name).toBe('IFCCOLUMN');
 expect(applyIfcDiff(snapshot,inverseIfcDiff(original,diff))).toEqual(original);expect((await extractIfc4x3Triangles(snapshot)).artifact?.some(x=>x.productId===product.id)).toBe(true);
});
test('round command refuses zero radius, foreign storey and extra rectangle fields',async()=>{
 const source=await readFile(new URL('./ifc-prism-rotated-storey.ifc',import.meta.url),'utf8'),snapshot=await parseIfc4x3Step(source),base={kind:'round-column',name:'Round',radius:.2,height:3,position:{x:1,y:2},storeyId:14n,guid:'0JJJJJJJJJJJJJJJJJJJJJ',containmentGuid:'0KKKKKKKKKKKKKKKKKKKKK'};
 for(const value of [{...base,radius:0},{...base,radius:-1},{...base,radius:Infinity},{...base,position:{x:Infinity,y:0}},{...base,storeyId:999n},{...base,guid:'2SkhtYdevDYu3Apw4TpmG5'},{...base,length:1}])expect(()=>drainIfcIoSteps(insertIfc4x3WallSteps(snapshot,value))).toThrow();
});

test('round storey traversal and transaction honor cancellation',async()=>{
 const source=await readFile(new URL('./ifc-prism-rotated-storey.ifc',import.meta.url),'utf8'),snapshot=await parseIfc4x3Step(source),before=structuredClone(snapshot),controller=new AbortController();controller.abort();
 const input={kind:'round-column',name:'Round',radius:.2,height:3,position:{x:1,y:2},storeyId:14n,guid:'0JJJJJJJJJJJJJJJJJJJJJ',containmentGuid:'0KKKKKKKKKKKKKKKKKKKKK'};
 await expect(runIfcIoSteps(insertIfc4x3WallSteps(snapshot,input),{signal:controller.signal},'round-column')).rejects.toThrow();expect(snapshot).toEqual(before);
});
