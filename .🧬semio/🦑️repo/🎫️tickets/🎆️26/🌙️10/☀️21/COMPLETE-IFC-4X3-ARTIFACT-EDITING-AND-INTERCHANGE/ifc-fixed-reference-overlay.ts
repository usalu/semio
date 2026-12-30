/** 🧰 Applies a guarded fixed-reference sweep candidate to current owners. */
import {readFileSync} from "node:fs";import {createHash} from "node:crypto";import {join} from "node:path";import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,()=>b);};
export function fixedReferenceUpdates(){
 const g=join(root,"🚪️io/geometry.ts"),sec=join(root,"🚪️io/geometry/sectioned-solid.ts"),p=join(root,"🚪️io/geometry/gradient-path.ts");
 for(const [file,expected] of [[g,"6e3edd96ebbf2a944f6ef97bad2110166e43c61401e8daa66a84aae818468e73"],[sec,"5c2c95f1072ece607bfabeb71e54d183e63362a4cfe173195fe16b1cd5b3c21d"],[p,"6be7c144798cc96def59651d6a59b23e6f8a47af750503d702e3672577b7aa20"]])if(createHash("sha256").update(readFileSync(file!,"utf8")).digest("hex")!==expected)throw Error("fixed-reference source changed: "+file);
 let path=readFileSync(p,"utf8");
 path=once(path,"curvatureBound:number}\nexport interface IfcGradientPose","curvatureBound:number;minimumForward:number}\nexport interface IfcGradientPose");
 path=once(path,"knots:readonly number[];at(station:number):IfcGradientPose}","knots:readonly number[];minimumHorizontal:number;at(station:number):IfcGradientPose}");
 path=once(path,"let first:PlanarPose|undefined,last:PlanarPose|undefined,station=0,curvatureBound=0;","let first:PlanarPose|undefined,last:PlanarPose|undefined,station=0,curvatureBound=0,minimumForward=1;");
 path=once(path,"    curvatureBound=Math.max(curvatureBound,Math.abs(entered.curvature),Math.abs(end.curvature));","    curvatureBound=Math.max(curvatureBound,Math.abs(entered.curvature),Math.abs(end.curvature));\n    if(vertical)minimumForward=Math.min(minimumForward,entered.tangent[0],end.tangent[0]);");
 path=once(path,"return {segments,first,last,length:station,curvatureBound};","return {segments,first,last,length:station,curvatureBound,minimumForward};");
 path=once(path,"    length:vertical.length,knots,","    length:vertical.length,knots,minimumHorizontal:vertical.minimumForward,");
 let section=readFileSync(sec,"utf8")+"\n"+readFileSync(join(import.meta.dirname,"ifc-fixed-reference-candidate.ts"),"utf8");
 let geometry=readFileSync(g,"utf8");
 geometry=once(geometry,'import {ifcHorizontalSectionedSolidSteps}', 'import {ifcFixedReferenceSteps,ifcHorizontalSectionedSolidSteps}');
 geometry=once(geometry,"'IFCSECTIONEDSOLIDHORIZONTAL']);","'IFCSECTIONEDSOLIDHORIZONTAL','IFCFIXEDREFERENCESWEPTAREASOLID']);");
 const a='          if(item.name==="IFCSECTIONEDSOLIDHORIZONTAL"){';
 geometry=once(geometry,a,`          if(item.name==="IFCFIXEDREFERENCESWEPTAREASOLID"){
            try{
              const mesh=await runIfcIoSteps(ifcFixedReferenceSteps(graph,item,frame,scale,captured.curveSampling,remainingValues,top.id===item.id?representation:undefined),control,"fixed-reference");
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,"represented");
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
              diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }
`+a);
 return new Map([[g,geometry],[sec,section],[p,path]]);
}
