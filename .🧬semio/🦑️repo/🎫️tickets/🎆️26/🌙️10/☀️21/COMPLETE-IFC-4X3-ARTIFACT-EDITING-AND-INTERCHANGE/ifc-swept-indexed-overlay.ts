/** 🛠️ Builds the guarded source changes for native bent sweep previews. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

function once(source:string,before:string,after:string):string {
  const pos=source.indexOf(before);
  if(pos<0||source.indexOf(before,pos+before.length)>=0)throw new Error("Bent sweep source anchor changed: "+before.slice(0,100));
  return source.slice(0,pos)+after+source.slice(pos+before.length);
}

export function sweptIndexedUpdates():Map<string,string> {
  const from=(path:string)=>readFileSync(resolve(root,path),"utf8");
  const owner=(path:string)=>readFileSync(resolve(import.meta.dir,path),"utf8");
  const sweep=owner("ifc-swept-indexed-candidate.ts");
  const csg='import {ifcCsgSolidSteps,ifcStraightSweptDiskSteps} from "./geometry/csg.ts";';
  const imported=csg+'\nimport {ifcIndexedBentSweepSteps} from "./geometry/swept-indexed.ts";';
  const direct='🚪️io/geometry.ts',type='🚪️io/type-preview.ts';
  let geometry=once(from(direct),csg,imported);
  geometry=once(geometry,
    `if(item.name==='IFCSWEPTDISKSOLID'){const mesh=await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-disk');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}`,
    `if(item.name==='IFCSWEPTDISKSOLID'){
            try{
              const bent=await runIfcIoSteps(ifcIndexedBentSweepSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-indexed');
              const mesh=bent??await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-disk');
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');
              if(bent)diagnostics.push({code:'geometry.swept-preview',severity:'warning',message:'Bent swept disk is displayed as a sampled surface preview',entityIds:[product.id,item.id]});
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==='io.cancelled')throw error;
              diagnostics.push({code:error.code,severity:'warning',message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }`);
  let types=once(from(type),csg,imported);
  types=once(types,
    'mesh=await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-disk");',
    `try{
      const bent=await runIfcIoSteps(ifcIndexedBentSweepSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-indexed");
      mesh=bent??await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,world,scale,captured.curveSampling,remaining),control,"type-swept-disk");
      if(bent)diagnostics.push({code:"geometry.swept-preview",severity:"warning",message:"Bent swept disk is displayed as a sampled surface preview",entityIds:[typeId,map.id,item.id]});
     }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
      diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[typeId,map.id,item.id]});
      continue;
     }`);
  const centerline='🧪️prototype/open-indexed-curve.ts';
  let curve=from(centerline);
  curve='import {ifcCircularArc} from "../🚪️io/geometry/circular-arc.ts";\n'+curve;
  curve=curve.replace(/^const cross=.+\n/mu,"");
  const start=curve.indexOf("   const p=ownedPoints[ids[0]!]");
  const stop=curve.indexOf("   const bound=radius*norm;",start);
  if(start<0||stop<start)throw new Error("Indexed centerline no longer contains its circular arc fit");
  curve=curve.slice(0,start)+`   const p=ownedPoints[ids[0]!]!,middle=ownedPoints[ids[1]!]!,end=ownedPoints[ids[2]!]!;
   const fit=ifcCircularArc(p,middle,end);
   if(!fit)return fail();
   const {center,radius,radial:x,normal:z,transverse:y,middle:mid,finish,conditioning}=fit;
`+curve.slice(stop);
  curve=once(curve,"Math.sqrt(n2)","conditioning");
  const app='🧪️prototype/app.ts';
  let ui=from(app);
  ui=once(ui,'findingTitle: "Diagnostics",','findingTitle: "Diagnostics", findingSweptPreview: "The bent sweep is shown as a sampled surface.",');
  ui=once(ui,'findingTitle: "Diagnosen",','findingTitle: "Diagnosen", findingSweptPreview: "Die Vorschau zeigt die gekrümmte Sweep-Fläche als Näherung.",');
  ui=once(ui,'? text.findingLinearFallback : finding.message;', '? text.findingLinearFallback : finding.code === "geometry.swept-preview" ? text.findingSweptPreview : finding.message;');
  return new Map([[direct,geometry],[type,types],[centerline,curve],[app,ui],["🚪️io/geometry/swept-indexed.ts",sweep],["🚪️io/geometry/circular-arc.ts",owner("ifc-circular-arc-candidate.ts")]].map(([path,contents])=>[resolve(root,path!),contents!]));
}
