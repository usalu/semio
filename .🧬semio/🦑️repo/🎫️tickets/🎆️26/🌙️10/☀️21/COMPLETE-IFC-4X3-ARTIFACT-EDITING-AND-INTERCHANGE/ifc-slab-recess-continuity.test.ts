import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,resolve } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import { applySlabRecess } from "./ifc-slab-recess-overlay.ts";
import { applySlabRecessContinuity } from "./ifc-slab-recess-continuity.ts";
import cases from "./ifc-slab-recess-continuity-cases.json";
import schema from "./ifc-slab-recess-continuity.schema.json";
const ticket=dirname(fileURLToPath(import.meta.url)),generated = resolve(process.env.IFC_CAPTURE_DIR ?? resolve(ticket, "🗑️generated"), "ifc-slab-recess-continuity"),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
await mkdir(generated,{recursive:true});
const base=await readFile(resolve(ticket,"🗑️generated/ifc-slab-removal-draft-conflict-source/7.proposed"),"utf8");
async function load(name:string,code:string){code=code.replace(/from "(\.{1,2}\/[^\"]+)"/g,(_,path)=>`from "${pathToFileURL(resolve(root,"🧪️prototype",path)).href}"`);const file=resolve(generated,name+".ts");await writeFile(file,code);return import(pathToFileURL(file).href);}
const original=await load("base",base),candidate=await load("candidate",applySlabRecessContinuity(applySlabRecess(base)));
const {parseIfc4x3Step,writeIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{validateIfc4x3Express}=await import(root+"/🧬️schema/⚖️validation/population.ts");
const first={hostId:21n,position:{x:-1,y:0},length:1,width:1,openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ",relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"};
const recess={...first,position:{x:1,y:0},depth:0.1,openingGuid:"0LLLLLLLLLLLLLLLLLLLLL",relationGuid:"0MMMMMMMMMMMMMMMMMMMMM"};
const next={...first,position:{x:0,y:1},length:0.5,width:0.5,openingGuid:"0NNNNNNNNNNNNNNNNNNNNN",relationGuid:"0OOOOOOOOOOOOOOOOOOOOO"};
async function host(){let text=await readFile(resolve(ticket,"ifc-wall-opening-authored.ifc"),"utf8");text=text.replace("#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);","#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,3.);").replace("#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);","#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,0.2);").replace("#21=IFCWALL(","#21=IFCSLAB(");const s=await parseIfc4x3Step(text);s.entities=s.entities.filter((e:{id:bigint})=>e.id<=25n);return s;}
async function mixed(){const s=await host(),h=await IfcEditHistory.create(s);await h.executeAsync({mutation:"applyDiff",diff:await candidate.insertIfc4x3RectangularSlabCut(s,first)},0);await h.executeAsync({mutation:"applyDiff",diff:await candidate.insertIfc4x3RectangularSlabRecess(h.snapshot,recess)},1);return h.snapshot;}
test("R107 through-cut output unchanged when no recess exists",async()=>{const s=await host();expect(await candidate.insertIfc4x3RectangularSlabCut(s,first)).toEqual(await original.insertIfc4x3RectangularSlabCut(s,first));const h=await IfcEditHistory.create(s);await h.executeAsync({mutation:"applyDiff",diff:await original.insertIfc4x3RectangularSlabCut(s,first)},0);expect(await candidate.insertIfc4x3RectangularSlabCut(h.snapshot,next)).toEqual(await original.insertIfc4x3RectangularSlabCut(h.snapshot,next));});
test("neutral disjoint continuations preserve all native rows and exact history",async()=>{
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  for(const row of cases){const s=await mixed(),before=structuredClone(s),command={...next,position:{x:row.x,y:row.y},length:row.length,width:row.width};
    if(!row.accepted){await expect(candidate.insertIfc4x3RectangularSlabCut(s,command),row.name).rejects.toThrow();expect(s).toEqual(before);continue;}
    const old=await writeIfc4x3Step(s),h=await IfcEditHistory.create(s),diff=await candidate.insertIfc4x3RectangularSlabCut(s,command);await h.executeAsync({mutation:"applyDiff",diff},0);
    expect(h.snapshot.entities.slice(0,before.entities.length)).toEqual(before.entities);const result=await validateIfc4x3Express(h.snapshot);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);
    const after=await writeIfc4x3Step(h.snapshot);await writeFile(resolve(generated,"three.ifc"),after);await h.undoAsync(1);expect(await writeIfc4x3Step(h.snapshot)).toBe(old);await h.redoAsync(2);expect(await writeIfc4x3Step(h.snapshot)).toBe(after);
    const full=h.snapshot,removal=await candidate.removeIfc4x3RectangularSlabCut(full,{hostId:21n,openingId:48n}),deleted=new Set(removal.entities.removed.map((x:{id:bigint})=>x.id));await h.executeAsync({mutation:"applyDiff",diff:removal},3);
    expect(h.snapshot.entities).toEqual(full.entities.filter((e:{id:bigint})=>!deleted.has(e.id)));const removed=await writeIfc4x3Step(h.snapshot);await writeFile(resolve(generated,"removed.ifc"),removed);await h.undoAsync(4);expect(await writeIfc4x3Step(h.snapshot)).toBe(after);await h.redoAsync(5);expect(await writeIfc4x3Step(h.snapshot)).toBe(removed);
  }
});
test("malformed and metadata-bearing recesses refuse before editing",async()=>{for(const kind of ["bottom","not-top","through-depth","metadata","shared"]){const s=await mixed(),find=(id:bigint)=>s.entities.find((e:{id:bigint})=>e.id===id);
  if(kind==="bottom")find(38n).args[0].value[2]={kind:"integer",value:0n};if(kind==="not-top")find(45n).args[3]={kind:"integer",value:0n};if(kind==="through-depth")find(38n).args[0].value[2]={kind:"integer",value:-1n};if(kind==="metadata")find(48n).args[2]={kind:"string",value:"foreign name"};if(kind==="shared")s.entities.push({id:60n,name:"IFCDIRECTION",complex:[],args:[{kind:"reference",value:43n}]});
  const before=structuredClone(s);await expect(kind==="metadata"?candidate.removeIfc4x3RectangularSlabCut(s,{hostId:21n,openingId:48n}):candidate.insertIfc4x3RectangularSlabCut(s,next),kind).rejects.toThrow();if(kind==="metadata")await expect(candidate.insertIfc4x3RectangularSlabRecess(s,{...next,depth:0.1})).rejects.toThrow();expect(s).toEqual(before);
}});
test("a second separated recess is admissible",async()=>{const s=await mixed(),before=structuredClone(s),diff=await candidate.insertIfc4x3RectangularSlabRecess(s,{...next,depth:0.05});expect(diff.entities.added).toHaveLength(12);expect(s).toEqual(before);const h=await IfcEditHistory.create(s);await h.executeAsync({mutation:"applyDiff",diff},0);const result=await validateIfc4x3Express(h.snapshot);expect([result.complete,result.valid,result.diagnostics.length]).toEqual([true,true,0]);await writeFile(resolve(generated,"two-recesses.ifc"),await writeIfc4x3Step(h.snapshot));});
