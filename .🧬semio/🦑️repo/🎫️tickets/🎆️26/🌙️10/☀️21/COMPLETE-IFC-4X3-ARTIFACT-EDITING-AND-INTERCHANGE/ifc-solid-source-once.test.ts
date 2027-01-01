/** 🧪 Keeps native preview source traversal linear across certificate families. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";
import fixture from "./ifc-solid-source-once-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {createIfcPreviewSolidCertifier}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);

test("both proof families use one bounded STEP parse and one exact coordinate pass",async()=>{
 const source=await makeDistinctSolidFixture();
 let passes=0;
 const certify=createIfcPreviewSolidCertifier(source,{progress:(event:{phase:string;completed:number})=>{
  if(event.phase==="parse-source"&&event.completed===4096)passes++;
 }});
 const results=await Promise.all(fixture.items.map(id=>certify(BigInt(id))));
 expect(results.map((solid:{item:bigint})=>Number(solid.item))).toEqual(fixture.items);
 expect(results.map((solid:{triangles:unknown[]})=>solid.triangles.length)).toEqual(fixture.triangles);
 expect(passes).toBe(fixture.sourcePasses);
});

test("an exact input owner cannot certify a different source or request",async()=>{
 const {IfcExactSolidInput}=await import(pathToFileURL(resolve(dir,"ifc-exact-solid-input.ts")).href);
 const {prepareIfcPlanarConvexSolid}=await import(pathToFileURL(resolve(dir,"planar-convex-solid.ts")).href);
 const source=await makeDistinctSolidFixture(),request={};
 const owner=new IfcExactSolidInput(source,request);
 await expect(prepareIfcPlanarConvexSolid(source+" ",request,owner)).rejects.toThrow("ifc.brep.exact-input.owner");
 await expect(prepareIfcPlanarConvexSolid(source,{},owner)).rejects.toThrow("ifc.brep.exact-input.owner");
 const certify=await prepareIfcPlanarConvexSolid(source,request,owner);
 expect((await certify(2600n)).triangles.length).toBe(6);
});
