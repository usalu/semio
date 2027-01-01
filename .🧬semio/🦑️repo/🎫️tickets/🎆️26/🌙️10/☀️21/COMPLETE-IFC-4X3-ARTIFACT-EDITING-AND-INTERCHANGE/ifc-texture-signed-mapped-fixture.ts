/** 🏗️ Authors separate occurrence and type-owned tessellation representations. */
import assert from "node:assert/strict";
import {makeSignedTextureFixture} from "./ifc-texture-signed-fixture.ts";
import type cases from "./ifc-texture-signed-cases.json";

function once(source:string,from:string,to:string):string{
 assert.equal(source.split(from).length,2,from);
 return source.replace(from,()=>to);
}

/** 🖼️ Uses an identity IfcMappedItem to place the native type tessellation. */
export async function makeSignedMappedTextureFixture(vector:typeof cases.cases[number]):Promise<string>{
 const source=await makeSignedTextureFixture(vector,true);
 const original="#1002=IFCPRODUCTDEFINITIONSHAPE($,$,(#46));";
 const occurrence=[
  "#1002=IFCPRODUCTDEFINITIONSHAPE($,$,(#1004));",
  "#1004=IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));",
  "#1005=IFCMAPPEDITEM(#44,#1006);",
  "#1006=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#47,1.,$);",
 ].join("\n");
 return once(source,original,occurrence);
}
