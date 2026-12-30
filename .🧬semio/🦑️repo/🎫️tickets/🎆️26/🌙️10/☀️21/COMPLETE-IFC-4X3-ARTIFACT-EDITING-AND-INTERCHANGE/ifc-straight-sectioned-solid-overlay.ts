/** 🎞️ Isolated source evaluation for straight native IFC sectioned solids. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
export const geometry=join(root,"🚪️io","geometry.ts");
export const sectioned=join(root,"🚪️io","geometry","sectioned-solid.ts");
const once=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor.slice(0,200));
  return source.replace(anchor,()=>result);
};
export function sectionedGeometrySource(source:string):string {
  const match='import {ifcGridPlacementSteps} from "./geometry/grid-placement.ts";';
  source=once(source,match,match+'\nimport {ifcStraightSectionedSolidSteps} from "./geometry/sectioned-solid.ts";');
  source=once(source,"'IFCREVOLVEDAREASOLID','IFCSWEPTDISKSOLID'", "'IFCREVOLVEDAREASOLID','IFCSWEPTDISKSOLID','IFCSECTIONEDSOLIDHORIZONTAL'");
  const anchor='          if(item.name==="IFCEXTRUDEDAREASOLID"){';
  return once(source,anchor,`          if(item.name==="IFCSECTIONEDSOLIDHORIZONTAL"){
            try{
              const mesh=await runIfcIoSteps(ifcStraightSectionedSolidSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,"sectioned-solid");
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,"represented");
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
              diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }
`+anchor);
}
export function updates():Map<string,string> {
  const domain=readFileSync(join(import.meta.dirname,"ifc-straight-sectioned-solid-proposed.ts"),"utf8");
  return new Map([[geometry,sectionedGeometrySource(readFileSync(geometry,"utf8"))],[sectioned,domain]]);
}
