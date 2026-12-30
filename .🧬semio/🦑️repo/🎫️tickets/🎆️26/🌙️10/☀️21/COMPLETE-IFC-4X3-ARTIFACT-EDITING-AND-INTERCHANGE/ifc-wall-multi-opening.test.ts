import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step,writeIfc4x3Step,ifcReal}=await import(root+"/🚪️io/step.ts");
const {extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");
const {IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");
const author=await import(root+"/🧬️schema/🏗️authoring/wall.ts");
const run=(g:any)=>{let r=g.next();while(!r.done)r=g.next();return r.value};
const source=async()=>parseIfc4x3Step(await readFile(root+"/📚️examples/🎬️demo/🏗️.ifc","utf8"));
const door={hostId:16n,position:{x:-1.1,y:0,z:0},length:1,thickness:0.4,height:2.1,openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ",relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"};
const window={...door,position:{x:1,y:0,z:1.5},length:0.5,height:0.5,openingGuid:"0MMMMMMMMMMMMMMMMMMMMM",relationGuid:"0NNNNNNNNNNNNNNNNNNNNN"};
const add=(snapshot:any,input:any)=>run((author as any).insertIfc4x3WallOpeningSteps(snapshot,input));
async function first(){const original=await source(),history=await IfcEditHistory.create(original);await history.executeAsync({mutation:"applyDiff",diff:add(original,door)},0);return {original,history};}
function volume(mesh:any){let v=0;for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((id:number)=>mesh.positions[id]);v+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}return Math.abs(v);}
test("two disjoint authored openings yield 1.93 m³ and reversible exact bytes",async()=>{
 const {original,history}=await first(),one=history.snapshot,before=structuredClone(one),oneText=await writeIfc4x3Step(one),diff=add(one,window);
 expect(one).toEqual(before);await history.executeAsync({mutation:"applyDiff",diff},1);
 const two=history.snapshot,twoText=await writeIfc4x3Step(two);
 for(const entity of before.entities)expect(two.entities.find((e:any)=>e.id===entity.id)).toEqual(entity);
 const result=await extractIfc4x3Triangles(two,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
 expect(result.diagnostics.filter((d:any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
 expect(volume(result.artifact!.find((m:any)=>m.productId===16n))).toBeCloseTo(1.93,8);
 await writeFile(new URL("./🗑️generated/ifc-wall-two-authored.ifc",import.meta.url),twoText);
 await history.undoAsync(2);expect(await writeIfc4x3Step(history.snapshot)).toBe(oneText);
 await history.redoAsync(3);expect(await writeIfc4x3Step(history.snapshot)).toBe(twoText);
 expect(original.entities.length).toBe(16);
});
for(const variant of ["overlap","touch","wrong-profile","rotated","wrong-context","duplicate-relation","shared-opening","bad-placement","non-through","outside-host","malformed-relation"])test("refuse "+variant+" without source mutation",async()=>{
 const {history}=await first(),snapshot=history.snapshot, opening=snapshot.entities.find((e:any)=>e.name==="IFCOPENINGELEMENT"),relation=snapshot.entities.find((e:any)=>e.name==="IFCRELVOIDSELEMENT");
 const get=(id:bigint)=>snapshot.entities.find((e:any)=>e.id===id);
 const placement=get(opening.args[5].value),axis=get(placement.args[1].value),shape=get(opening.args[6].value),body=get(shape.args[2].value[0].value),solid=get(body.args[3].value[0].value),profile=get(solid.args[0].value);
 let next:any=window;
 if(variant==="overlap")next={...window,position:{x:-1.1,y:0,z:1}};
 if(variant==="touch")next={...window,position:{x:-0.35,y:0,z:1}};
 if(variant==="malformed-relation")relation.args.push({kind:"unset"});
 if(variant==="wrong-profile")profile.name="IFCCIRCLEPROFILEDEF";
 if(variant==="rotated")axis.args[2]={kind:"reference",value:2n};
 if(variant==="wrong-context")body.args[0]={kind:"reference",value:999n};
 if(variant==="bad-placement")placement.args[0]={kind:"reference",value:999n};
 if(variant==="non-through")profile.args[4]=ifcReal(0.1);
 if(variant==="outside-host"){const point=get(axis.args[0].value);point.args[0].value[0]={kind:"integer",value:10n};}
 if(variant==="duplicate-relation"||variant==="shared-opening"){const copy=structuredClone(relation);copy.id=999n;if(variant==="shared-opening")copy.args[4]={kind:"reference",value:8n};snapshot.entities.push(copy);}
 const before=structuredClone(snapshot);
 expect(()=>add(snapshot,next)).toThrow();expect(snapshot).toEqual(before);
});

test("existing cutters overlapping each other refuse a third even when it is disjoint",async()=>{
 const {history}=await first(),one=history.snapshot;await history.executeAsync({mutation:"applyDiff",diff:add(one,window)},1);
 const snapshot=history.snapshot,openings=snapshot.entities.filter((e:any)=>e.name==="IFCOPENINGELEMENT"),get=(id:bigint)=>snapshot.entities.find((e:any)=>e.id===id);
 const placement=get(openings[1].args[5].value),axis=get(placement.args[1].value),point=get(axis.args[0].value);point.args[0].value[0]=ifcReal(-1.1);
 const before=structuredClone(snapshot),third={...window,position:{x:0,y:0,z:2.5},length:0.2,height:0.2,openingGuid:"0OOOOOOOOOOOOOOOOOOOOO",relationGuid:"0PPPPPPPPPPPPPPPPPPPPP"};
 expect(()=>add(snapshot,third)).toThrow();expect(snapshot).toEqual(before);
});
test("an existing fill relation is preserved when a disjoint opening is added",async()=>{
 const {history}=await first(),snapshot=history.snapshot,opening=snapshot.entities.find((e:any)=>e.name==="IFCOPENINGELEMENT");
 const fill={id:999n,name:"IFCRELFILLSELEMENT",args:[{kind:"string",value:"0QQQQQQQQQQQQQQQQQQQQQ"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"reference",value:opening.id},{kind:"reference",value:16n}],complex:[]};
 snapshot.entities.push(fill);
 const before=structuredClone(snapshot),diff=add(snapshot,window);
 expect(snapshot).toEqual(before);expect(diff.entities.modified).toBeUndefined();expect(snapshot.entities.find((e:any)=>e.id===999n)).toEqual(fill);
});

test("refuses a new cut before pair comparisons exceed the preview roster limit", async () => {
  const snapshot = await source();
  for (let index = 0; index < 255; index++) {
    snapshot.entities.push({
      id: BigInt(index + 100), name: "IFCRELVOIDSELEMENT", complex: [],
      args: [{ kind: "string", value: "0" + index.toString(36).toUpperCase().padStart(21, "0") }, { kind: "unset" },
        { kind: "unset" }, { kind: "unset" }, { kind: "reference", value: 16n }, { kind: "reference", value: 999n }],
    });
  }
  const original = structuredClone(snapshot);
  expect(() => add(snapshot, door)).toThrow("opening.limit");
  expect(snapshot).toEqual(original);
});
