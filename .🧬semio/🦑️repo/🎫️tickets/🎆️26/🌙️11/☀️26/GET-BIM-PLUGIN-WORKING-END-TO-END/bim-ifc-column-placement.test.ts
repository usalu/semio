import {test,expect} from "bun:test";
import {readFile,mkdir} from "node:fs/promises";
import {join} from "node:path";
import {Matrix4,Vector3} from "three";
import {ifcColumnPlacementV1,ifcColumnPlacementExpectedV1 as expected} from "./bim-ifc-column-placement-fixture.ts";
import {verifyIfcColumnPlacementV1} from "./bim-ifc-column-placement-model.ts";
import {captureScopedBrowserSuiteV1} from "./bim-scoped-browser-suite.ts";
import {ifcColumnPlacementScopeFilesV1,ifcColumnPlacementProofV1} from "./bim-ifc-column-placement-proof.ts";

function snapshot(){
 const columns:Record<string,unknown>={},column_types:Record<string,unknown>={};
 for(const [index,entry] of expected.accepted.entries()){
  const type="ifcTypeGuid" in entry?"ifc-"+entry.ifcTypeGuid:"type-"+index;column_types[type]={name:"ifcTypeName" in entry?entry.ifcTypeName:"Other type",profile:{Rectangle:{width:entry.width,depth:entry.depth}}};
  columns["ifc-"+entry.guid]={name:entry.name,storey:"ground",column_type:type,position:{x:entry.position[0],y:entry.position[1]},base_offset:entry.baseOffset,rotation:entry.rotation,top:{Unconnected:{height:entry.height}}};
 }
 return {columns,column_types,storeys:{ground:{}}};
}
test("physical IFC4 and machine-readable geometry match the captured inputs",async()=>{
 expect(await readFile(join(import.meta.dir,"ifc-column-placement.ifc"),"utf8")).toBe(ifcColumnPlacementV1);
 expect(JSON.parse(await readFile(join(import.meta.dir,"ifc-column-placement.json"),"utf8"))).toEqual(expected);
 expect(ifcColumnPlacementV1).toContain("FILE_SCHEMA(('IFC4'))");
 const columns=[...ifcColumnPlacementV1.matchAll(/#\d+=IFCCOLUMN\('([^']+)',\$,'([^']+)',\$,\$,#[0-9]+,#[0-9]+,\$,.COLUMN.\);/g)];
 expect(new Set(columns.map(row=>row[1]))).toEqual(new Set([...expected.accepted.map(row=>row.guid),...expected.skipped.map(row=>row.guid)]));
 for(const row of columns)expect(row[1]).toMatch(/^[0-3][0-9A-Za-z_$]{21}$/u);
 expect(ifcColumnPlacementV1).toContain("#100=IFCCOLUMNTYPE(\u00270000000000000000000020\u0027,");
 expect(ifcColumnPlacementV1).toContain("#101=IFCRELDEFINESBYTYPE(\u00270000000000000000000021\u0027,$,$,$,(#34),#100);");
 expect(ifcColumnPlacementV1).not.toContain("Semio_Authoring");
 expect(ifcColumnPlacementV1).toContain("IFCREPRESENTATIONMAP(#122,#129)");
 expect(ifcColumnPlacementV1).toContain("#129=IFCSHAPEREPRESENTATION(#4,\u0027Body\u0027,\u0027SweptSolid\u0027,(#128));");
 expect(ifcColumnPlacementV1).toContain("#128=IFCEXTRUDEDAREASOLID(#25,#27,#20,3.2);");
 expect(ifcColumnPlacementV1).toContain("IFCCARTESIANPOINT((0.5,0.,0.))");
 expect(ifcColumnPlacementV1).toContain("IFCDIRECTION((0.,0.,2.))");expect(ifcColumnPlacementV1).toContain("IFCDIRECTION((0.,1.,1.))");
});
test("third-party three.js composes the actual STEP placement graph",()=>{
 const entities=new Map([...ifcColumnPlacementV1.matchAll(/^#(\d+)=(.+);$/gm)].map(row=>[Number(row[1]),row[2]!]));
 const entity=(id:number)=>{const value=entities.get(id);if(!value)throw Error("Missing STEP entity "+id);return value};
 const refs=(value:string)=>[...value.matchAll(/#(\d+)/g)].map(row=>Number(row[1]));
 for(const value of entities.values())for(const id of refs(value))expect(entities.has(id)).toBe(true);
 const coordinates=(id:number)=>{const raw=/\(\(([^)]+)\)\)/.exec(entity(id));if(!raw)throw Error("Expected STEP coordinates");return raw[1]!.split(",").map(Number)};
 const frame=(id:number)=>{const value=entity(id),links=refs(value),pos=coordinates(links[0]!);const two=value.startsWith("IFCAXIS2PLACEMENT2D"),dir=two?links[1]:links[2];const d=dir===undefined?[1,0]:coordinates(dir);return new Matrix4().makeTranslation(pos[0]!,pos[1]!,pos[2]??0).multiply(new Matrix4().makeRotationZ(Math.atan2(d[1]!,d[0]!)))};
 const pairs=[[33,28],[51,46],[91,86],[119,28,112,113]] as const;
 for(const [index,[placementId,solidId,targetId,mapId]] of pairs.entries()){
  const product=expected.accepted[index]!,solid=refs(entity(solidId)),profile=refs(entity(solid[0]!));
  const history: Matrix4[] = [];
  const seen = new Set<number>();
  let current: number | undefined = placementId;
  while (current !== undefined) {
   expect(seen.has(current)).toBe(false);
   seen.add(current);
   const item = entity(current);
   expect(item.startsWith("IFCLOCALPLACEMENT(")).toBe(true);
   const links = refs(item);
   history.push(frame(links.at(-1)!));
   current = links.length === 2 ? links[0] : undefined;
  }
  if ("worldPlacementDepth" in product) expect(history.length).toBe(product.worldPlacementDepth);
  const matrix = history.reverse().reduce((world, local) => world.multiply(local), new Matrix4());
  if(targetId!==undefined){const target=entity(targetId),parts=refs(target),point=coordinates(parts[2]!),axis=coordinates(parts[0]!);expect(entity(mapId!)).toBe("IFCREPRESENTATIONMAP(#2,#29)");expect(target).toContain(",1.,");matrix.multiply(new Matrix4().makeTranslation(point[0]!,point[1]!,point[2]!).multiply(new Matrix4().makeRotationZ(Math.atan2(axis[1]!,axis[0]!))));}
  matrix.multiply(frame(solid[1]!)).multiply(frame(profile[0]!));
  const position=new Vector3(0,0,0).applyMatrix4(matrix),xaxis=new Vector3(1,0,0).transformDirection(matrix);
  const extrusion=coordinates(solid[2]!);const base=position.z+(extrusion[2]!<0?-product.height:0);
  expect(position.x).toBeCloseTo(product.position[0],10);expect(position.y).toBeCloseTo(product.position[1],10);expect(base).toBeCloseTo(product.baseOffset,10);
  expect(xaxis.x).toBeCloseTo(Math.cos(product.rotation),10);expect(xaxis.y).toBeCloseTo(Math.sin(product.rotation),10);
  expect(entity(solid[0]!)).toEndWith(","+product.width+","+product.depth+")");expect(entity(solidId)).toEndWith(","+product.height+")");
 }
});
test("native model checker accepts exact fixture and rejects geometry or tilted import",()=>{
 const good=snapshot();expect(verifyIfcColumnPlacementV1(good)).toEqual({columns:4,skipped:2});
 const wrong=snapshot();(wrong.columns["ifc-"+expected.accepted[0].guid] as any).position.x+=0.1;expect(()=>verifyIfcColumnPlacementV1(wrong)).toThrow("differs");
 const downward=snapshot();(downward.columns["ifc-"+expected.accepted[2].guid] as any).base_offset+=expected.accepted[2].height;expect(()=>verifyIfcColumnPlacementV1(downward)).toThrow("differs");
 const wrongType=snapshot();(wrongType.column_types["ifc-"+expected.accepted[0].ifcTypeGuid] as any).name="foreign";expect(()=>verifyIfcColumnPlacementV1(wrongType)).toThrow("type differs");
 const zeroProfile=snapshot();(zeroProfile.column_types["ifc-"+expected.accepted[0].ifcTypeGuid] as any).profile.Rectangle.width=0;expect(()=>verifyIfcColumnPlacementV1(zeroProfile)).toThrow("differs");
 const wrongKind=snapshot();(wrongKind.column_types["ifc-"+expected.accepted[0].ifcTypeGuid] as any).profile.Rectangle.width=0.8;expect(()=>verifyIfcColumnPlacementV1(wrongKind)).toThrow("differs");
 const tilted=snapshot();(tilted.columns as any)["ifc-"+expected.skipped[0].guid]={};expect(()=>verifyIfcColumnPlacementV1(tilted)).toThrow("population");
 const ambiguous=snapshot();(ambiguous.columns as any)["ifc-"+expected.skipped[1].guid]={};expect(()=>verifyIfcColumnPlacementV1(ambiguous)).toThrow("population");
});
test("guarded browser scenario captures only its explicit inputs",async()=>{
 const folder=join(import.meta.dir,"🗑️generated");await mkdir(folder,{recursive:true});
 const suite=await captureScopedBrowserSuiteV1({folder,sourceRoot:process.cwd(),supportRoot:import.meta.dir,paths:ifcColumnPlacementScopeFilesV1});
 try {expect(suite.manifest.files.slice(-ifcColumnPlacementScopeFilesV1.length).map(row=>row.path)).toEqual([...ifcColumnPlacementScopeFilesV1]);expect(await suite.verify()).toBe(true)}
 finally {await suite.close()}
},30_000);

test("guarded candidate refuses missing sealed receipts before launch",async()=>{await expect(ifcColumnPlacementProofV1("1".repeat(64),"2".repeat(64),new AbortController().signal)).rejects.toThrow("requires an existing sealed candidate")});
