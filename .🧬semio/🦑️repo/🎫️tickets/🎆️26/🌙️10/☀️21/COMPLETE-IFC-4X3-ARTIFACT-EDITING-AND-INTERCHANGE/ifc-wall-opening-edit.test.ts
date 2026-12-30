import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "./ifc-wall-opening-edit-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step,writeIfc4x3Step}=await import(root+"/🚪️io/step.ts");
const {IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const author=await import(root+"/🧬️schema/🏗️authoring/wall.ts");
const run=(g:any)=>{let r=g.next();while(!r.done)r=g.next();return r.value};
const command={hostId:BigInt(cases.hostId),openingId:BigInt(cases.openingId),...cases.after};
const source=async()=>parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc",import.meta.url),"utf8"));
const edit=(s:any,c=command)=>run((author as any).editIfc4x3WallOpeningSteps(s,c));
test("edit preserves opening identities and history",async()=>{const s=await source(),before=structuredClone(s),old=await writeIfc4x3Step(s),h=await IfcEditHistory.create(s),diff=edit(s);expect(s).toEqual(before);expect(diff.entities.added).toBeUndefined();expect(diff.entities.removed).toBeUndefined();await h.executeAsync({mutation:"applyDiff",diff},0);const changed=await writeIfc4x3Step(h.snapshot);expect(changed).not.toBe(old);await writeFile(new URL("./🗑️generated/ifc-wall-opening-edited.ifc",import.meta.url),changed);await h.undoAsync(1);expect(await writeIfc4x3Step(h.snapshot)).toBe(old);await h.redoAsync(2);expect(await writeIfc4x3Step(h.snapshot)).toBe(changed);});
test("rejects unsafe dimensions and missing host without changes",async()=>{const s=await source(),before=structuredClone(s);for(const c of [{...command,length:0},{...command,position:{x:10,y:0,z:1}},{...command,hostId:999n}])expect(()=>edit(s,c)).toThrow();expect(s).toEqual(before);});
test("rejects fill and shared changed support",async()=>{for(const kind of ["fill","shared"]){const s=await source(),opening=s.entities.find((e:any)=>e.id===33n),p=s.entities.find((e:any)=>e.id===opening.args[5].value),axis=s.entities.find((e:any)=>e.id===p.args[1].value),point=axis.args[0].value;if(kind==="fill")s.entities.push({id:999n,name:"IFCRELFILLSELEMENT",complex:[],args:[{kind:"string",value:"0QQQQQQQQQQQQQQQQQQQQQ"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"reference",value:33n},{kind:"reference",value:21n}]});else s.entities.push({id:999n,name:"IFCAXIS2PLACEMENT3D",complex:[],args:[{kind:"reference",value:point},{kind:"unset"},{kind:"unset"}]});const before=structuredClone(s);expect(()=>edit(s)).toThrow();expect(s).toEqual(before);}});

test("inspect returns validated current dimensions and refuses foreign host",async()=>{const s=await source();const inspect=(hostId:bigint)=>run((author as any).inspectIfc4x3WallOpeningSteps(s,{hostId,openingId:33n}));expect(inspect(21n)).toEqual({hostId:21n,relationId:34n,position:{x:0,y:0,z:1},length:1,thickness:0.4,height:1});expect(inspect(999n)).toBeUndefined();expect(run((author as any).inspectIfc4x3WallOpeningSteps(s,{openingId:33n})).hostId).toBe(21n);});

test("planner yields and can be abandoned without mutation",async()=>{const s=await source(),before=structuredClone(s),g=(author as any).editIfc4x3WallOpeningSteps(s,command);expect(g.next().done).toBe(false);g.return();expect(s).toEqual(before);});

test("refuses an indirectly shared axis",async()=>{const s=await source(),opening=s.entities.find((e:any)=>e.id===33n),placement=s.entities.find((e:any)=>e.id===opening.args[5].value);s.entities.push({id:999n,name:"IFCLOCALPLACEMENT",complex:[],args:[{kind:"unset"},{kind:"reference",value:placement.args[1].value}]});const before=structuredClone(s);expect(()=>edit(s)).toThrow("opening.shared");expect(s).toEqual(before);});

test("refuses overlap with a second opening",async()=>{const s=await source(),h=await IfcEditHistory.create(s),second={hostId:21n,position:{x:-1,y:0,z:1},length:0.5,thickness:0.4,height:1,openingGuid:"0MMMMMMMMMMMMMMMMMMMMM",relationGuid:"0NNNNNNNNNNNNNNNNNNNNN"};await h.executeAsync({mutation:"applyDiff",diff:run((author as any).insertIfc4x3WallOpeningSteps(s,second))},0);const snapshot=h.snapshot,before=structuredClone(snapshot);expect(()=>edit(snapshot,{...command,position:{x:-1,y:0,z:1}})).toThrow("opening.overlap");expect(snapshot).toEqual(before);});
