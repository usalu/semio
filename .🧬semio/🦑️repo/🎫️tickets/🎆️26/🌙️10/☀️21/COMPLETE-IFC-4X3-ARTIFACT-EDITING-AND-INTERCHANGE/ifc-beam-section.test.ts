import {makeIfcSectionFixture} from "./ifc-section-fixture.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import vector from "./ifc-beam-section-cases.json";
import schema from "./ifc-beam-section.schema.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),prototype=resolve(root,"🧪️prototype"),ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE");
const candidate=await import(prototype+"/extrusion.ts");
const {parseIfc4x3Step,writeIfc4x3Step,ifcReal}=await import(root+"/🚪️io/step.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{validateIfc4x3Express}=await import(root+"/🧬️schema/⚖️validation/population.ts"),{declaredField}=await import(prototype+"/model-fields.ts");
const beams = () => makeIfcSectionFixture("beam","plain");
function identity(s:any,guid:string){const get=(id:bigint)=>s.entities.find((e:any)=>e.id===id),id=(v:any)=>v.value,beam=s.entities.find((e:any)=>e.name==="IFCBEAM"&&e.args[0].value===guid),shape=get(id(declaredField(beam,"REPRESENTATION").value)),body=get(id(declaredField(shape,"REPRESENTATIONS").value.value[0])),solid=get(id(declaredField(body,"ITEMS").value.value[0])),profile=get(id(declaredField(solid,"SWEPTAREA").value));return {beam,solid,profile};}
const values=({length,width,height}:{length:number;width:number;height:number})=>[ifcReal(length),ifcReal(width),ifcReal(height)] as const;
test("schema-first atomic dimensions with exact history",async()=>{
  expect(new Ajv().compile(schema)(vector)).toBe(true);const s=await beams(),before=structuredClone(s),first=identity(s,vector.guids[0]!.beam),second=identity(s,vector.guids[1]!.beam),target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{});
  expect([target.value,target.section.width.value,target.section.height.value]).toEqual([vector.before.length,vector.before.width,vector.before.height]);
  const diff=candidate.beamDimensionsDiff(target,...values(vector.after)),h=await IfcEditHistory.create(s),old=await writeIfc4x3Step(s);expect(diff.entities.modified).toHaveLength(2);expect(s).toEqual(before);
  await h.executeAsync({mutation:"applyDiff",diff},0);const edited=h.snapshot,result=await validateIfc4x3Express(edited);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);expect(identity(edited,vector.guids[1]!.beam)).toEqual(second);
  const after=await writeIfc4x3Step(edited);const capture=resolve(process.env.IFC_CAPTURE_DIR ?? resolve(ticket,"🗑️generated"));await writeFile(resolve(capture,"ifc-beam-section-before.ifc"),old);await writeFile(resolve(capture,"ifc-beam-section-after.ifc"),after);await h.undoAsync(1);expect(await writeIfc4x3Step(h.snapshot)).toBe(old);await h.redoAsync(2);expect(await writeIfc4x3Step(h.snapshot)).toBe(after);
  const again=await candidate.inspectExtrusionDepth(await parseIfc4x3Step(after),first.beam.id,first.solid.id,{});expect([again.value,again.section.width.value,again.section.height.value]).toEqual([vector.after.length,vector.after.width,vector.after.height]);
});
test("shared profile denies section but preserves length inspection",async()=>{
  const s=await beams(),first=identity(s,vector.guids[0]!.beam),second=identity(s,vector.guids[1]!.beam),h=await IfcEditHistory.create(s),field=declaredField(second.solid,"SWEPTAREA");await h.executeAsync({mutation:"setEntityValue",id:second.solid.id,index:field.index,path:[],value:{kind:"reference",value:first.profile.id}},0);
  const shared=h.snapshot,result=await validateIfc4x3Express(shared);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);
  for(const item of [first,second]){const target=await candidate.inspectExtrusionDepth(shared,item.beam.id,item.solid.id,{});expect(target?.value).toBe(vector.before.length);expect(target?.section).toBeUndefined();expect(()=>candidate.beamDimensionsDiff(target,...values(vector.after))).toThrow("beam.section-unavailable");}
});
test("header references deny section without hiding length",async()=>{for(const key of ["fileDescription","fileName","fileSchema"]){const s=await beams(),first=identity(s,vector.guids[0]!.beam);s.header[key].push({kind:"aggregate",value:[{kind:"reference",value:first.profile.id}]});const target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{});expect(target?.value).toBe(vector.before.length);expect(target?.section).toBeUndefined();}});
test("invalid dimensions and cancellation are refused",async()=>{const s=await beams(),first=identity(s,vector.guids[0]!.beam),target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{}),good=values(vector.after);for(const index of [0,1,2])for(const bad of [ifcReal(0),ifcReal(-1),{kind:"real",value:{bits:0x7ff0000000000000n}},{kind:"integer",value:1n}]){const args=[...good];args[index]=bad;expect(()=>candidate.beamDimensionsDiff(target,...args)).toThrow();}const controller=new AbortController();controller.abort();await expect(candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{signal:controller.signal})).rejects.toThrow();});
