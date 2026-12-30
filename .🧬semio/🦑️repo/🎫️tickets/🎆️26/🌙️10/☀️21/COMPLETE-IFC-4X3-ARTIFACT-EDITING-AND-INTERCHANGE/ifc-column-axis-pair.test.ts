import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import dimensions from "./ifc-column-section.json";
const convert = (v: typeof dimensions.before) => ({length:v.height,width:v.width,height:v.depth});
const vector = {before:convert(dimensions.before),after:convert(dimensions.after),guids:dimensions.guids.map((beam,i)=>({beam,containment:dimensions.containments[i]!}))};
import schema from "./ifc-column-section.schema.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),prototype=resolve(root,"🧪️prototype"),ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE");
const candidate=await import(prototype+"/extrusion.ts");
const {parseIfc4x3Step,writeIfc4x3Step,ifcReal}=await import(root+"/🚪️io/step.ts"),{runIfcIoSteps}=await import(root+"/🚪️io/control.ts"),{insertIfc4x3WallSteps}=await import(root+"/🧬️schema/🏗️authoring/wall.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{validateIfc4x3Express}=await import(root+"/🧬️schema/⚖️validation/population.ts"),{declaredField}=await import(prototype+"/model-fields.ts");
const fixture=(await readFile(resolve(ticket,"ifc-prism-rotated-storey.ifc"),"utf8")).replace("#27=IFCDIRECTION((0.,1.,0.));","#27=IFCDIRECTION((0.8660254037844386,0.5,0.));");
async function beams(){const source=await parseIfc4x3Step(fixture),h=await IfcEditHistory.create(source);for(let i=0;i<2;i++){const {beam,containment}=vector.guids[i]!,v=vector.before,input={kind:"column",name:`Beam ${i+1}`,length:v.width,thickness:v.height,height:v.length,position:{x:i===0?1:7,y:2},guid:beam,containmentGuid:containment};const diff=await runIfcIoSteps(insertIfc4x3WallSteps(h.snapshot,input),{},"beam-section-authoring");await h.executeAsync({mutation:"applyDiff",diff},i);}return h.snapshot;}
function identity(s:any,guid:string){const get=(id:bigint)=>s.entities.find((e:any)=>e.id===id),id=(v:any)=>v.value,beam=s.entities.find((e:any)=>e.name==="IFCCOLUMN"&&e.args[0].value===guid),shape=get(id(declaredField(beam,"REPRESENTATION").value)),body=get(id(declaredField(shape,"REPRESENTATIONS").value.value[0])),solid=get(id(declaredField(body,"ITEMS").value.value[0])),profile=get(id(declaredField(solid,"SWEPTAREA").value));return {beam,solid,profile};}
const values=({length,width,height}:{length:number;width:number;height:number})=>[ifcReal(length),ifcReal(width),ifcReal(height)] as const;
test("schema-first atomic dimensions with exact history",async()=>{
  expect(new Ajv2020().compile(schema)(dimensions)).toBe(true);const s=await beams(),before=structuredClone(s),first=identity(s,vector.guids[0]!.beam),second=identity(s,vector.guids[1]!.beam),target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{});
  expect([target.value,target.section.width.value,target.section.height.value]).toEqual([vector.before.length,vector.before.width,vector.before.height]);
  const diff=candidate.beamDimensionsDiff(target,...values(vector.after)),h=await IfcEditHistory.create(s),old=await writeIfc4x3Step(s);expect(diff.entities.modified).toHaveLength(2);expect(s).toEqual(before);
  await h.executeAsync({mutation:"applyDiff",diff},0);const edited=h.snapshot,result=await validateIfc4x3Express(edited);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);expect(identity(edited,vector.guids[1]!.beam)).toEqual(second);
  const after=await writeIfc4x3Step(edited);const capture=resolve(process.env.IFC_CAPTURE_DIR ?? resolve(ticket,"🗑️generated"));await writeFile(resolve(capture,"ifc-column-axis-pair-before.ifc"),old);await writeFile(resolve(capture,"ifc-column-axis-pair-after.ifc"),after);await h.undoAsync(1);expect(await writeIfc4x3Step(h.snapshot)).toBe(old);await h.redoAsync(2);expect(await writeIfc4x3Step(h.snapshot)).toBe(after);
  const again=await candidate.inspectExtrusionDepth(await parseIfc4x3Step(after),first.beam.id,first.solid.id,{});expect([again.value,again.section.width.value,again.section.height.value]).toEqual([vector.after.length,vector.after.width,vector.after.height]);
});
test("shared profile denies column sizing",async()=>{
  const s=await beams(),first=identity(s,vector.guids[0]!.beam),second=identity(s,vector.guids[1]!.beam),h=await IfcEditHistory.create(s),field=declaredField(second.solid,"SWEPTAREA");await h.executeAsync({mutation:"setEntityValue",id:second.solid.id,index:field.index,path:[],value:{kind:"reference",value:first.profile.id}},0);
  const shared=h.snapshot,result=await validateIfc4x3Express(shared);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);
  for(const item of [first,second]){const target=await candidate.inspectExtrusionDepth(shared,item.beam.id,item.solid.id,{});expect(target).toBeUndefined();}
});
test("header references deny column sizing",async()=>{for(const key of ["fileDescription","fileName","fileSchema"]){const s=await beams(),first=identity(s,vector.guids[0]!.beam);s.header[key].push({kind:"aggregate",value:[{kind:"reference",value:first.profile.id}]});const target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{});expect(target).toBeUndefined();}});
test("invalid dimensions and cancellation are refused",async()=>{const s=await beams(),first=identity(s,vector.guids[0]!.beam),target=await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{}),good=values(vector.after);for(const index of [0,1,2])for(const bad of [ifcReal(0),ifcReal(-1),{kind:"real",value:{bits:0x7ff0000000000000n}},{kind:"integer",value:1n}]){const args=[...good];args[index]=bad;expect(()=>candidate.beamDimensionsDiff(target,...args)).toThrow();}const controller=new AbortController();controller.abort();await expect(candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{signal:controller.signal})).rejects.toThrow();});

test("refuses connected, voided and inclined columns",async()=>{
 const s=await beams(),first=identity(s,vector.guids[0]!.beam);
 for(const name of ["IFCRELCONNECTSELEMENTS","IFCRELVOIDSELEMENT"]){const copy=structuredClone(s);copy.entities.push({id:99990n,name,args:[{kind:"reference",value:first.beam.id}],complex:[]});const target=await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{});expect(target?.section).toBeUndefined();}
 const copy=structuredClone(s),product=copy.entities.find((e:any)=>e.id===first.beam.id),local=copy.entities.find((e:any)=>e.id===declaredField(product,"OBJECTPLACEMENT").value.value),axis=copy.entities.find((e:any)=>e.id===declaredField(local,"RELATIVEPLACEMENT").value.value),field=declaredField(axis,"AXIS");copy.entities.push({id:99991n,name:"IFCDIRECTION",args:[{kind:"aggregate",value:[ifcReal(1),ifcReal(0),ifcReal(0)]}],complex:[]});axis.args[field.index]={kind:"reference",value:99991n};expect((await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();
});

test("refuses cyclic placements and tilted context",async()=>{
 const s=await beams(),first=identity(s,vector.guids[0]!.beam);
 const cyclic=structuredClone(s),product=cyclic.entities.find((e:any)=>e.id===first.beam.id),local=cyclic.entities.find((e:any)=>e.id===declaredField(product,"OBJECTPLACEMENT").value.value),parent=declaredField(local,"PLACEMENTRELTO");local.args[parent.index]={kind:"reference",value:local.id};expect((await candidate.inspectExtrusionDepth(cyclic,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();
 const tilted=structuredClone(s),context=tilted.entities.find((e:any)=>e.name==="IFCGEOMETRICREPRESENTATIONCONTEXT"),axis=tilted.entities.find((e:any)=>e.id===declaredField(context,"WORLDCOORDINATESYSTEM").value.value),field=declaredField(axis,"AXIS");tilted.entities.push({id:99991n,name:"IFCDIRECTION",args:[{kind:"aggregate",value:[ifcReal(1),ifcReal(0),ifcReal(0)]}],complex:[]});axis.args[field.index]={kind:"reference",value:99991n};expect((await candidate.inspectExtrusionDepth(tilted,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();
});

test("refuses malformed locations, noncanonical directions, context dimension and containment slots",async()=>{
 const s=await beams(),first=identity(s,vector.guids[0]!.beam);
 const check=async(change:(s:any)=>void)=>{const copy=structuredClone(s);change(copy);expect((await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();};
 const axisOf=(s:any)=>{const product=s.entities.find((e:any)=>e.id===first.beam.id),local=s.entities.find((e:any)=>e.id===declaredField(product,"OBJECTPLACEMENT").value.value);return s.entities.find((e:any)=>e.id===declaredField(local,"RELATIVEPLACEMENT").value.value);};
 await check(s=>{const a=axisOf(s),field=declaredField(a,"LOCATION");a.args[field.index]={kind:"unset"};});
 await check(s=>{const a=axisOf(s),point=s.entities.find((e:any)=>e.id===declaredField(a,"LOCATION").value.value);point.args[0]={kind:"aggregate",value:[ifcReal(0),ifcReal(0)]};});
 await check(s=>{const a=axisOf(s),point=s.entities.find((e:any)=>e.id===declaredField(a,"LOCATION").value.value);point.args[0]={kind:"aggregate",value:[ifcReal(1e101),ifcReal(0),ifcReal(0)]};});
 await check(s=>{const context=s.entities.find((e:any)=>e.name==="IFCGEOMETRICREPRESENTATIONCONTEXT"),field=declaredField(context,"COORDINATESPACEDIMENSION");context.args[field.index]={kind:"integer",value:2n};});
 await check(s=>{const direction=s.entities.find((e:any)=>e.id===declaredField(s.entities.find((e:any)=>e.id===first.solid.id),"EXTRUDEDDIRECTION").value.value);direction.args[0]={kind:"aggregate",value:[ifcReal(0),ifcReal(0),ifcReal(1e-310)]};});
 await check(s=>{const rel=s.entities.find((e:any)=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE" && e.args.some((v:any)=>v.kind==="aggregate"&&v.value.some((x:any)=>x.kind==="reference"&&x.value===first.beam.id))),field=declaredField(rel,"RELATINGSTRUCTURE");rel.args[field.index]={kind:"reference",value:first.beam.id};});
});

test("refuses degenerate, subnormal and huge horizontal yaw",async()=>{const s=await beams(),first=identity(s,vector.guids[0]!.beam);for(const n of [0,1e-310,1e101,Number.MAX_VALUE]){const copy=structuredClone(s),direction=copy.entities.find((e:any)=>e.id===27n);direction.args[0]={kind:"aggregate",value:[ifcReal(n),ifcReal(0),ifcReal(0)]};expect((await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();}});

test("refuses tilted and nonfinite yaw",async()=>{const s=await beams(),first=identity(s,vector.guids[0]!.beam);for(const ratios of [[ifcReal(1),ifcReal(0),ifcReal(1e-310)],[{kind:"real",value:{bits:0x7ff0000000000000n}},ifcReal(1),ifcReal(0)]]){const copy=structuredClone(s),direction=copy.entities.find((e:any)=>e.id===27n);direction.args[0]={kind:"aggregate",value:ratios};if(ratios[0].value?.bits===0x7ff0000000000000n) await expect(candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{})).rejects.toThrow(); else expect((await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();}});

test("paired defaults agree with preview while orphan axes and nonexact declarations refuse sections",async()=>{
 const s=await beams(),first=identity(s,vector.guids[0]!.beam),graphModule=await import(root+"/🚪️io/geometry.ts");
 const locate=(s:any)=>{const product=s.entities.find((e:any)=>e.id===first.beam.id),local=s.entities.find((e:any)=>e.id===declaredField(product,"OBJECTPLACEMENT").value.value);return s.entities.find((e:any)=>e.id===declaredField(local,"RELATIVEPLACEMENT").value.value);};
 const base=locate(s), initial=await graphModule.IfcGeometryGraph.capture(s);expect(initial.artifact).toBeDefined();expect(()=>initial.artifact.axis({kind:"reference",value:base.id})).not.toThrow();expect((await candidate.inspectExtrusionDepth(s,first.beam.id,first.solid.id,{})).section).toBeDefined();
 for(const field of ["AXIS","REFDIRECTION"]){const copy=structuredClone(s),axis=locate(copy),slot=declaredField(axis,field);axis.args[slot.index]={kind:"reference",value:field==="AXIS"?3n:27n};const graph=await graphModule.IfcGeometryGraph.capture(copy);expect(()=>graph.artifact.axis({kind:"reference",value:axis.id})).toThrow();const result=await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{});expect(result).toBeUndefined();}
 for(const kind of ["axis","point","direction","placement"]){const copy=structuredClone(s),product=copy.entities.find((e:any)=>e.id===first.beam.id),local=copy.entities.find((e:any)=>e.id===declaredField(product,"OBJECTPLACEMENT").value.value),axis=locate(copy),point=copy.entities.find((e:any)=>e.id===declaredField(axis,"LOCATION").value.value),direction=copy.entities.find((e:any)=>e.id===31n),target=kind==="axis"?axis:kind==="point"?point:kind==="direction"?direction:local;target.args.push({kind:"unset"});expect((await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{}))?.section).toBeUndefined();}
});

test("refuses orphan axes on parent placements and world context",async()=>{const s=await beams(),first=identity(s,vector.guids[0]!.beam);for(const [id,slot] of [[28n,1],[28n,2],[2n,1],[2n,2]] as const){const copy=structuredClone(s),axis=copy.entities.find((e:any)=>e.id===id);axis.args[slot]=id===28n?{kind:"unset"}:{kind:"reference",value:slot===1?3n:27n};const result=await candidate.inspectExtrusionDepth(copy,first.beam.id,first.solid.id,{});expect(result).toBeUndefined();}});
