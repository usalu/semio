/** 🎨 Produces the asymmetric IFC signed-repeat authority fixture. */
import assert from "node:assert/strict";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import type cases from "./ifc-texture-signed-cases.json";

const before="#53=IFCTEXTUREVERTEXLIST(((0.,0.),(1.,0.),(0.,1.),(1.,1.)));";
const format=(value:number)=>Number.isInteger(value)?value+".":String(value);
function once(s:string,from:string,to:string){
 assert.equal(s.split(from).length,2,from);
 return s.replace(from,()=>to);
}
export async function makeSignedTextureFixture(vector:typeof cases.cases[number],placed:boolean){
 let source=(await makeIfcTexturePreviewFixture({preserveTransform:vector.scale!==null,placed})).toString();
 source=once(source,before,"#53=IFCTEXTUREVERTEXLIST(("+vector.coordinates.map(pair=>"("+pair.map(format).join(",")+")").join(",")+"));");
 if(vector.scale!==null)source=once(source,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,48.);","#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,"+format(vector.scale)+");");
 if(!vector.repeatT)source=once(source,"#57=IFCPIXELTEXTURE(.T.,.T.,","#57=IFCPIXELTEXTURE(.T.,.F.,");
 return source;
}

