/** 🧱 Constructs one closed, outward, positively styled textured cube type. */
import assert from "node:assert/strict";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import vector from "./ifc-positive-solid-fixture.json";

const real=(value:number)=>Number.isInteger(value)?value+".":String(value);
const rows=(values:number[][],convert:(n:number)=>string=String)=>"("+values.map(row=>"("+row.map(convert).join(",")+")").join(",")+")";
const replace=(source:string,id:number,body:string)=>{const pattern=new RegExp("^#"+id+"\\s*=.*;$","gmu"),matches=[...source.matchAll(pattern)];assert.equal(matches.length,1);return source.replace(pattern,()=>"#"+id+"="+body+";");};

/** 🎨 Returns source with one direct type representation and no reflected mapping. */
export async function makePositiveSolidFixture():Promise<string>{
 let source=(await makeIfcTexturePreviewFixture()).toString("utf8");
 source=replace(source,49,"IFCCARTESIANPOINTLIST3D("+rows(vector.points,real)+",$)");
 source=replace(source,48,"IFCTRIANGULATEDFACESET(#49,$,.T.,"+rows(vector.triangles.map(row=>row.map(index=>index+1)))+",$)");
 source=replace(source,53,"IFCTEXTUREVERTEXLIST("+rows(vector.uv,real)+")");
 source=replace(source,51,"IFCINDEXEDTRIANGLETEXTUREMAP((#57),#48,#53,"+rows(vector.uvIndices)+")");
 source=replace(source,52,"IFCSURFACESTYLE($,.POSITIVE.,(#54,#55))");
 return source;
}
