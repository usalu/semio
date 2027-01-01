/** 🧩 Provides a virtual PnIndex decoder without changing the published source. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

export const pnSourcePath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/indexed-uv.ts");

/** 🧭 Retains authored UV ordering while mapping only positions through PnIndex. */
export function pnTextureSource():string{
 let body=readFileSync(pnSourcePath,"utf8");
 const replace=(before:string,after:string)=>{assert.equal(body.split(before).length,2,before);body=body.replace(before,()=>after);};
 replace('const pn=await field(target,"IFCTRIANGULATEDFACESET","PnIndex");if(pn.kind!=="unset")throw new IfcStepError("texture.pn-unsupported","Texture composition requires an absent PnIndex");',
  'const pnValue=await field(target,"IFCTRIANGULATEDFACESET","PnIndex"),pn=pnValue.kind==="unset"?undefined:ifcAggregate(pnValue);if(pn&&!pn.length)throw new IfcStepError("texture.indices","Present PnIndex must be nonempty");');
 replace('const values=uv.length*2+trianglesUV.length*6;', 'const values=uv.length*2+trianglesUV.length*6+(pn?.length??0);');
 replace('  const positionIndices:number[]=[];', '  const pnIndices:number[]|undefined=pn?[]:undefined,pnCount=pn?.length??0;if(pn)for(let i=0;i<pnCount;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"texture-pn",i,pnCount);const value=pn[i];if(value?.kind!=="integer"||value.value<1n||value.value>BigInt(points.length))throw new IfcStepError("texture.indices","PnIndex outside the declared point list");pnIndices!.push(Number(value.value-1n));}\n  const positionIndices:number[]=[];');
 replace('  const positionIndices:number[]=[];','  const normalsValue=await field(target,"IFCTRIANGULATEDFACESET","Normals"),normals=normalsValue.kind==="unset"?undefined:ifcAggregate(normalsValue);if(normals&&!normals.length)throw new IfcStepError("texture.indices","Present normals must be nonempty");\n  const positionIndices:number[]=[];');
 replace('value.value>BigInt(points.length))throw new IfcStepError("texture.indices","Position index outside the declared list");positionIndices.push(Number(value.value-1n));',
  'value.value>BigInt(pnIndices?.length??points.length))throw new IfcStepError("texture.indices","Position index outside the declared list");const raw=Number(value.value-1n);if(normals&&raw>=normals.length)throw new IfcStepError("texture.indices","Normal index outside the declared list");positionIndices.push(pnIndices?pnIndices[raw]!:raw);');
 return body;
}

/** 🧪 Installs only the virtual decoder for an isolated proof process. */
export async function installPnTextureOverlay(){
 plugin({name:"ifc-texture-pn",setup(builder){builder.onLoad({filter:/[/\\]indexed-uv\.ts$/u},({path})=>{assert.equal(path,pnSourcePath);return{contents:pnTextureSource(),loader:"ts"};});}});
 return import(pathToFileURL(pnSourcePath).href);
}
