import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
export const preimage="9325011418e98647e6b9f4f43c11b18f98b92722241ea1f05ee057d3cbb1d012";
export function facetedTypeSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("faceted type anchor: "+a.slice(0,100));input=input.replace(a,b);};
 rep('import {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";','import {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";\nimport {ifcFacetedBrepSteps} from "./geometry/faceted-brep.ts";\nimport {ifcMatrixOrientation} from "./orientation.ts";');
 rep('    }else if(item.name==="IFCEXTRUDEDAREASOLID") {',`    }else if(item.name==="IFCFACETEDBREP"||item.name==="IFCFACETEDBREPWITHVOIDS") {
     mesh=await runIfcIoSteps(ifcFacetedBrepSteps(graph,item,world,scale,remaining),control,"type-facets");
     if(ifcMatrixOrientation(world)<0){function* reverse():Generator<void,void,void>{for(let at=0;at<mesh.indices.length;at+=3){yield;[mesh.indices[at+1],mesh.indices[at+2]]=[mesh.indices[at+2]!,mesh.indices[at+1]!];}}await runIfcIoSteps(reverse(),control,"type-facets-orientation");}
    }else if(item.name==="IFCEXTRUDEDAREASOLID") {`);
 rep("Type preview supports triangulated and polygonal face sets, extruded area solids and revolved area solids","Type preview supports triangulated and polygonal face sets, faceted BReps, extruded area solids and revolved area solids");
 rep("Type preview contains geometry only; materials, textures and closed-solid verification are omitted","Type preview contains geometry only; materials and textures are omitted and closed-solid verification varies by item");
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("faceted type preimage changed");const content=facetedTypeSource(before);plugin({name:"faceted-type",setup(build){build.onLoad({filter:/type-preview[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}
