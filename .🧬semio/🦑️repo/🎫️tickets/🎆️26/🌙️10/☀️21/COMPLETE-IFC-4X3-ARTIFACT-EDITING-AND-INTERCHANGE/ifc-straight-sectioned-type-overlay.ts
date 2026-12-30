/** 🎛️ Reuses the native section evaluator for mapped type bodies. */
import assert from "node:assert/strict";
import {resolve} from "node:path";

export const typePreview=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts");
const once=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,()=>result);
};
export function sectionedTypeSource(source:string):string {
  const marker='import {IfcStepError} from "./step.ts";';
  source=once(source,marker,marker+'\nimport {ifcStraightSectionedSolidSteps} from "./geometry/sectioned-solid.ts";');
  const next=`    }else if(item.name==="IFCSECTIONEDSOLIDHORIZONTAL") {
     const orientation=ifcMatrixOrientation(world);
     if(!orientation)throw new IfcStepError("geometry.placement","Finite nonsingular geometry frame required");
     try{
      mesh=await runIfcIoSteps(ifcStraightSectionedSolidSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-sectioned-solid");
     }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
      diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[typeId,map.id,item.id]});
      continue;
     }
     if(orientation<0)await runIfcIoSteps(reverseTypeWinding(mesh),control,"type-sectioned-solid-orientation");
    }else if(item.name==="IFCREVOLVEDAREASOLID") {`;
  source=once(source,'    }else if(item.name==="IFCREVOLVEDAREASOLID") {',next);
  return once(source,'extruded area solids and revolved area solids','extruded and revolved area solids, and supported straight sectioned solids');
}
