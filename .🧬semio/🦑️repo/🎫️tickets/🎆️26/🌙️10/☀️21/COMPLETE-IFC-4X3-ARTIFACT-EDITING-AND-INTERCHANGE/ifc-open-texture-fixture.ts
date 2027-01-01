/** 📐 Constructs one explicitly open IFC tessellation with two separately oriented planar strips. */
import assert from "node:assert/strict";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import fixture from "./ifc-open-texture-case.json";

const real=(n:number)=>Number.isInteger(n)?n+".":String(n);
const aggregate=(rows:number[][],convert:(n:number)=>string=String)=>"("+rows.map(row=>"("+row.map(convert).join(",")+")").join(",")+")";
function row(source:string,id:number,value:string):string{
 const target=new RegExp("^#"+id+"=.*;$","gmu");
 assert.equal([...source.matchAll(target)].length,1);
 return source.replace(target,()=>"#"+id+"="+value+";");
}

/** 🪟 Returns native IFC source with an explicit false Closed flag and authored face winding. */
export async function makeOpenTextureFixture():Promise<string>{
 let source=await makePositiveSolidFixture();
 source=row(source,49,"IFCCARTESIANPOINTLIST3D("+aggregate(fixture.points,real)+",$)");
 source=row(source,48,"IFCTRIANGULATEDFACESET(#49,$,.F.,"+aggregate(fixture.faces)+",$)");
 source=row(source,51,"IFCINDEXEDTRIANGLETEXTUREMAP((#57),#48,#53,"+aggregate(fixture.uvIndices)+")");
 return row(source,53,"IFCTEXTUREVERTEXLIST("+aggregate(fixture.uv,real)+")");
}
