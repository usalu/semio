import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import fixture from "./editor-ownership.json" with {type:"json"};
test("editor owner projections preserve foreign input without claiming it",async()=>{
 const valid=new Ajv().compile({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["id","dialect","schema","kinds","schemas","formats"]}}}});
 expect(valid(fixture)).toBe(true);
 for(const row of fixture.cases){
  const owned=row.kinds.filter(kind=>kind.id===row.dialect);
  expect([...new Set([row.dialect,row.schema,...owned.map(kind=>kind.schema)])]).toEqual(row.schemas);
  expect(owned.flatMap(kind=>kind.exportFormats)).toEqual(row.formats);
 }
 const source=await readFile(new URL("../../🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain("kind.id == app.dialect.artifact_kind");
});

test("the GIS descriptor keeps its cross-kind input without a second Map owner",async()=>{
 const descriptor=JSON.parse(await readFile(new URL("../../../../../../../../🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json",import.meta.url),"utf8"));
 const editors=descriptor.manifest.apps.filter((app:any)=>app.role==="editor");
 const claims=editors.flatMap((app:any)=>[...new Set([app.dialect.artifactKind,app.io.artifactSchema,...app.artifactKinds.filter((kind:any)=>kind.id===app.dialect.artifactKind).map((kind:any)=>kind.schema)])].map(schema=>({schema,app:app.id})));
 expect(claims.filter((row:any)=>row.schema==="gis.map").map((row:any)=>row.app)).toEqual(["s.gis.gismap@1/*#editor"]);
 expect(claims.filter((row:any)=>row.schema==="gis.terrain").map((row:any)=>row.app)).toEqual(["s.gis.gisterrain@1/*#editor"]);
 const terrain=editors.find((app:any)=>app.id==="s.gis.gisterrain@1/*#editor");
 expect(terrain.io.ports.some((port:any)=>port.id==="map:in" && port.kindId==="s.gis.gismap")).toBe(true);
 expect(terrain.artifactKinds.some((kind:any)=>kind.id==="s.gis.gismap")).toBe(true);
});

test("owner uniqueness rejects distinct editors and accepts repeated registration",async()=>{
 const fixture=JSON.parse(await readFile(new URL("./folder-custody.json",import.meta.url),"utf8"));
 for(const row of fixture.owners){
  const matching=row.declarations.filter((value:string[])=>value[0]===row.schema);
  const unique=new Set(matching.map((value:string[])=>JSON.stringify([value[1],value[2]])));
  expect(unique.size===1).toBe(row.accepted);
 }
});
