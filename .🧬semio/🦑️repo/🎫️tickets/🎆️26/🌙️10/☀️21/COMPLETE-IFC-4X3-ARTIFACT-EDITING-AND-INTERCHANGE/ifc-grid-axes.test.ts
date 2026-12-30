import {expect,test} from "bun:test";
import {resolve} from "node:path";
import cases from "./ifc-grid-axes-cases.json";
import tags from "./ifc-grid-labels-cases.json";

if(process.env.IFC_GRID_AXES_OVERLAY==="1")(await import("./ifc-grid-axes-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts");
const {inspectAxisLines}=await import(root+"/🧪️prototype/axis-preview.ts");
const source=await Bun.file(root+"/🧪️fixtures/official/grid-placement.ifc").arrayBuffer();
const input=new TextDecoder().decode(source);

test("official authored grid footprint matches all world-space axes in metres",async()=>{
 expect(new Bun.CryptoHasher("sha256").update(source).digest("hex")).toBe(cases.sourceSha256);
 const snapshot=await parseIfc4x3Step(input);
 const before=structuredClone(snapshot);
 const result=await inspectAxisLines(snapshot);
 expect(result.unsupported).toEqual([]);
 expect(result.lines).toEqual(cases.segments.map(({item,points})=>({kind:"grid",axisTag:tags.find(row=>row.curve===item)?.tag,productId:BigInt(cases.product),representationId:BigInt(cases.representation),itemId:BigInt(item),points})));
 expect(snapshot).toEqual(before);
});

test("ambiguous grid memberships and nonplanar coordinates refuse the complete overlay",async()=>{
 const mismatches=[
  ["(#115,#132,#149,#166,#183)","(#115,#115,#149,#166,#183)"],
  ["(#111,#128,#145,#162,#179,#196,#213,#230,#247,#264)","(#111,#128,#145,#162,#179,#196,#213,#230,#247,#111)"],
  ["(#111,#128,#145,#162,#179,#196,#213,#230,#247,#264)","(#111,#128,#145,#162,#179,#196,#213,#230,#247)"],
  ["#103= IFCCARTESIANPOINT((0.,0.));","#103= IFCCARTESIANPOINT((0.,0.,1.));"],
  ["(#51),#26);","(#52),#26);"],
  ["#286= IFCPRODUCTDEFINITIONSHAPE($,$,(#285));","#286= IFCPRODUCTDEFINITIONSHAPE($,$,(#285,#285));"],
 ];
 for(const [old,replacement] of mismatches){
  const changed=input.replace(old!,replacement!);
  expect(changed).not.toBe(input);
  const out=await inspectAxisLines(await parseIfc4x3Step(changed));
  expect(out.lines).toEqual([]);
  expect(out.unsupported).toEqual([BigInt(cases.representation)]);
 }
});

test("grid sense and authored set ordering are independent and grid traversal is cancellable",async()=>{
 const changed=input.replace("#115= IFCGRIDAXIS('5',#111,.T.);","#115= IFCGRIDAXIS('5',#111,.F.);").replace("(#111,#128,#145,#162,#179,#196,#213,#230,#247,#264)","(#128,#111,#145,#162,#179,#196,#213,#230,#247,#264)");
 const result=await inspectAxisLines(await parseIfc4x3Step(changed));
 expect(result.unsupported).toEqual([]);
 expect(result.lines.find((line:{itemId:bigint})=>line.itemId===111n)?.points).toEqual([cases.segments[0]!.points[1],cases.segments[0]!.points[0]]);
 const controller=new AbortController(),snapshot=await parseIfc4x3Step(input);
 let reached=false;
 await expect(inspectAxisLines(snapshot,{batchSize:1,signal:controller.signal,progress:(value:{phase:string})=>{if(value.phase==="axis-grid-membership"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
});
