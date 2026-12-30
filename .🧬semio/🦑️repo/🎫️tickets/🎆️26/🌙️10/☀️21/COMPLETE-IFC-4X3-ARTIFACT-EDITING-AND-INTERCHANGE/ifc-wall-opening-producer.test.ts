import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const author = await import(root + "/🧬️schema/🏗️authoring/wall.ts");
const { validateIfc4x3Express } = await import(root + "/🧬️schema/⚖️validation/population.ts");
const { IfcEditHistory } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");
function run(generator: Generator<unknown, any, unknown>) { let step=generator.next(); while(!step.done)step=generator.next(); return step.value; }
test("wall opening producer emits native void relationship without changing source",async()=>{
  const snapshot=await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc",import.meta.url),"utf8"));
  snapshot.entities=snapshot.entities.filter((e: any)=>e.id<=25n);
  const before=structuredClone(snapshot);
  const producer=(author as any).insertIfc4x3WallOpeningSteps;
  expect(typeof producer).toBe("function");
  const diff=run(producer(snapshot,{hostId:21n,position:{x:0,y:0,z:1},length:1,thickness:0.4,height:1,openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ",relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"}));
  expect(snapshot).toEqual(before);
  const added=diff.entities.added.map((entry: any)=>entry.entity);
  const opening=added.find((e: any)=>e.name==="IFCOPENINGELEMENT"), relation=added.find((e: any)=>e.name==="IFCRELVOIDSELEMENT");
  expect(opening).toBeDefined();
  expect(relation.args[4].value).toBe(21n);
  expect(relation.args[5].value).toBe(opening.id);
  const history=await IfcEditHistory.create(snapshot);
  await history.executeAsync({mutation:"applyDiff",diff},0);
  expect(history.snapshot.entities.find((e: any)=>e.id===25n)).toEqual(before.entities.find((e: any)=>e.id===25n));
  await history.undoAsync(1);
  expect(history.snapshot).toEqual(before);
});

const command = {hostId:16n,position:{x:0,y:0,z:1},length:1,thickness:0.4,height:1,openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ",relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"};
const demo = async()=>parseIfc4x3Step(await readFile(root + "/📚️examples/🎬️demo/🏗️.ifc","utf8"));
test("uncontained demo wall supports authored cut without adding containment",async()=>{
 const snapshot=await demo(),before=structuredClone(snapshot),diff=run((author as any).insertIfc4x3WallOpeningSteps(snapshot,command));
 const history=await IfcEditHistory.create(snapshot);await history.executeAsync({mutation:"applyDiff",diff},0);
 expect(history.snapshot.entities.some((e:any)=>e.name==="IFCRELCONTAINEDINSPATIALSTRUCTURE")).toBe(false);
 const validation=await validateIfc4x3Express(history.snapshot); expect([validation.complete,validation.valid,validation.diagnostics.length]).toEqual([true,true,0]);
 const {extractIfc4x3Triangles}=await import(root + "/🚪️io/geometry.ts");
 const result=await extractIfc4x3Triangles(history.snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
 expect(result.diagnostics.filter((d:any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
 const mesh=result.artifact!.find((m:any)=>m.productId===16n);
 let volume=0; for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((id:number)=>mesh.positions[id]);volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
 expect(Math.abs(volume)).toBeCloseTo(2.2,8);
 await history.undoAsync(1);expect(history.snapshot).toEqual(before);
});
for (const variant of ["wrong-profile","bad-axis","multiple-body","missing-unit","duplicate-guid","outside","existing-void","bad-containment"]) test("reject "+variant+" without source mutation",async()=>{
 const snapshot=await demo(),get=(id:bigint)=>snapshot.entities.find((e:any)=>e.id===id);
 let input:any={...command};
 if(variant==="wrong-profile")get(12n).name="IFCCIRCLEPROFILEDEF";
 if(variant==="bad-axis")get(4n).args[0]={kind:"reference",value:999n};
 if(variant==="multiple-body")get(15n).args[2].value.push({kind:"reference",value:14n});
 if(variant==="missing-unit")get(8n).args[8]={kind:"unset"};
 if(variant==="duplicate-guid")input.openingGuid="0BBBBBBBBBBBBBBBBBBBBB";
 if(variant==="outside")input.position={x:2,y:0,z:1};
 if(variant==="existing-void")snapshot.entities.push({id:17n,name:"IFCRELVOIDSELEMENT",args:[{kind:"string",value:"0LLLLLLLLLLLLLLLLLLLLL"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"reference",value:16n},{kind:"reference",value:999n}],complex:[]});
 if(variant==="bad-containment")snapshot.entities.push({id:17n,name:"IFCRELCONTAINEDINSPATIALSTRUCTURE",args:[{kind:"string",value:"0LLLLLLLLLLLLLLLLLLLLL"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"aggregate",value:[{kind:"reference",value:16n},{kind:"reference",value:999n}]},{kind:"reference",value:8n}],complex:[]});
 const before=structuredClone(snapshot);
 expect(()=>run((author as any).insertIfc4x3WallOpeningSteps(snapshot,input))).toThrow();
 expect(snapshot).toEqual(before);
});

test("unset rectangle profile position is admitted",async()=>{
 const snapshot=await demo();snapshot.entities.find((e:any)=>e.id===12n).args[2]={kind:"unset"};
 expect(run((author as any).insertIfc4x3WallOpeningSteps(snapshot,command)).entities.added.length).toBe(12);
});
test("one-direction body placement is rejected",async()=>{
 const snapshot=await demo();snapshot.entities.find((e:any)=>e.id===4n).args[1]={kind:"unset"};
 expect(()=>run((author as any).insertIfc4x3WallOpeningSteps(snapshot,command))).toThrow();
});
test("request values are captured before first yield",async()=>{
 const snapshot=await demo(),request={...command,position:{...command.position}},generator=(author as any).insertIfc4x3WallOpeningSteps(snapshot,request);
 expect(generator.next().done).toBe(false);request.position.z=9;request.length=100;request.openingGuid="bad";
 const diff=run(generator),history=await IfcEditHistory.create(snapshot);await history.executeAsync({mutation:"applyDiff",diff},0);
 const {extractIfc4x3Triangles}=await import(root + "/🚪️io/geometry.ts");
 const result=await extractIfc4x3Triangles(history.snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
 expect(result.diagnostics.filter((d:any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
 expect(result.artifact?.some((m:any)=>m.productId===16n)).toBe(true);
});
test("closing an interrupted generator leaves the source untouched",async()=>{
 const snapshot=await demo(),before=structuredClone(snapshot),generator=(author as any).insertIfc4x3WallOpeningSteps(snapshot,command);
 expect(generator.next().done).toBe(false);generator.return(undefined);expect(snapshot).toEqual(before);
});

test("long context and containment rosters yield before refusal",async()=>{
 for(const kind of ["contexts","containment"]){
  const snapshot=await demo();
  if(kind==="contexts")snapshot.entities.find((e:any)=>e.id===8n).args[7].value.push(...Array.from({length:300},()=>({kind:"reference",value:5n})));
  else snapshot.entities.push({id:17n,name:"IFCRELCONTAINEDINSPATIALSTRUCTURE",args:[{kind:"string",value:"0LLLLLLLLLLLLLLLLLLLLL"},{kind:"unset"},{kind:"unset"},{kind:"unset"},{kind:"aggregate",value:Array.from({length:300},()=>({kind:"reference",value:16n}))},{kind:"reference",value:8n}],complex:[]});
  const before=structuredClone(snapshot),generator=(author as any).insertIfc4x3WallOpeningSteps(snapshot,command);
  let yields=0,threw=false;
  try { for(;;){const next=generator.next();if(next.done)break;yields++;} } catch { threw=true; }
  expect(threw).toBe(true);expect(yields).toBeGreaterThan(300);expect(snapshot).toEqual(before);
 }
});

test("millimetre wall opening follows its rotated and elevated original placement", async () => {
  const carrier = await readFile(resolve(root, "📚️examples/🎬️demo/🏗️.ifc"), "utf8");
  const source = carrier.replace("#6=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)", "#6=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)")
    .replace("#9=IFCLOCALPLACEMENT($,#4);", "#9=IFCLOCALPLACEMENT($,#20);")
    .replace("#11,4.,0.2)", "#11,4000.,200.)")
    .replace("#4,#2,3.)", "#4,#2,3000.)")
    .replace("ENDSEC;\nEND-ISO", "#17=IFCCARTESIANPOINT((10000.,20000.,5000.));\n#18=IFCDIRECTION((0.,1.,0.));\n#20=IFCAXIS2PLACEMENT3D(#17,#2,#18);\nENDSEC;\nEND-ISO");
  const original = await parseIfc4x3Step(source);
  const history = await IfcEditHistory.create(original);
  const diff = run((author as any).insertIfc4x3WallOpeningSteps(original, command));
  await history.executeAsync({ mutation: "applyDiff", diff }, 0);
  const { extractIfc4x3Triangles } = await import(root + "/🚪️io/geometry.ts");
  const result = await extractIfc4x3Triangles(history.snapshot, { batchSize: 4096, booleanEvaluation: { maxWork: 8_000_000 } });
  expect(result.diagnostics).toEqual([]);
  const mesh = result.artifact!.find(item => item.productId === 16n)!;
  const lower = [9.9, 18, 5], upper = [10.1, 22, 8];
  for (const axis of [0, 1, 2]) {
    const values = mesh.positions.map(point => point[axis]);
    expect(Math.min(...values)).toBeCloseTo(lower[axis], 10);
    expect(Math.max(...values)).toBeCloseTo(upper[axis], 10);
  }
  expect(mesh.indices.length / 3).toBeGreaterThan(12);
  await history.undoAsync(1);
  expect(history.snapshot).toEqual(original);
});

test("floor-level opening produces a 1.98 m³ cut and exact serialized undo",async()=>{
 const snapshot=await demo(),before=structuredClone(snapshot),{writeIfc4x3Step}=await import(root + "/🚪️io/step.ts"),original=await writeIfc4x3Step(snapshot);
 const diff=run((author as any).insertIfc4x3WallOpeningSteps(snapshot,{...command,position:{x:0,y:0,z:0},height:2.1}));
 expect(snapshot).toEqual(before);
 const history=await IfcEditHistory.create(snapshot);await history.executeAsync({mutation:"applyDiff",diff},0);
 const {extractIfc4x3Triangles}=await import(root + "/🚪️io/geometry.ts");
 const result=await extractIfc4x3Triangles(history.snapshot,{batchSize:4096,booleanEvaluation:{maxWork:8_000_000}});
 expect(result.diagnostics.filter((d:any)=>d.code==="geometry.opening-subtraction")).toEqual([]);
 const mesh=result.artifact!.find((m:any)=>m.productId===16n);let volume=0;
 for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((id:number)=>mesh.positions[id]);volume+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}
 expect(Math.abs(volume)).toBeCloseTo(1.98,8);
 await history.undoAsync(1);expect(await writeIfc4x3Step(history.snapshot)).toBe(original);expect(history.snapshot).toEqual(before);
});

test("opening below floor is rejected without source mutation",async()=>{
 const snapshot=await demo(),before=structuredClone(snapshot);
 expect(()=>run((author as any).insertIfc4x3WallOpeningSteps(snapshot,{...command,position:{x:0,y:0,z:-0.001},height:2.1}))).toThrow("opening.outside-host");
 expect(snapshot).toEqual(before);
});
