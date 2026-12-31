/** 🧱 Isolates provable column metadata in the full checked-in Psets graph. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {original} from "./ifc4-depth-proof.ts";
const replace=(source:string,before:string,after:string)=>{assert.equal(source.split(before).length,2,before);return source.replace(before,()=>after)};
/** 📐 Keeps the original column/type/material graph while excluding two ambiguous numeric metadata links. */
export function columnQtoPsetsFixture(){
 const originalSource=original();assert.equal(createHash("sha256").update(originalSource).digest("hex"),"0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78");
 const custom="#1201=IFCRELDEFINESBYPROPERTIES('3TaEAiY50LVUaZa7JYZCcU',$,$,$,(#512),#1200);\n",type="(#137,#139)",withoutCustom=replace(originalSource,custom,""),withoutNumericType=replace(originalSource,type,"(#139)"),before=replace(withoutCustom,type,"(#139)");let after=before;
 for(const [old,next] of [["#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);","#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,4.);"],["#1038=IFCQUANTITYLENGTH('Length',$,$,3.,$);","#1038=IFCQUANTITYLENGTH('Length',$,$,4.,$);"],["#1040=IFCQUANTITYVOLUME('GrossVolume',$,$,0.27,$);","#1040=IFCQUANTITYVOLUME('GrossVolume',$,$,0.36,$);"],["#1041=IFCQUANTITYVOLUME('NetVolume',$,$,0.27,$);","#1041=IFCQUANTITYVOLUME('NetVolume',$,$,0.36,$);"]] as const)after=replace(after,old,next);
 return {original:originalSource,withoutCustom,withoutNumericType,before,after};
}
