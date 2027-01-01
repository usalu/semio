import {prepareIfcAuthoredClosedSolid} from "./authored-closed-solid.ts";
import {prepareIfcPlanarClosedSolid} from "./planar-convex-solid.ts";
import type {IfcIoControl} from "../step.ts";
import {IfcExactSolidInput} from "./ifc-exact-solid-input.ts";

/** 🎯 Applies the complete spline-box and closed planar certificates without relaxing either. */
export async function certifyIfcPreviewSolid(source:string,item:bigint,control:IfcIoControl){
 return createIfcPreviewSolidCertifier(source,control)(item);
}

/** 🔒 Keeps each proof's source literals and limits bound to one preview request. */
export function createIfcPreviewSolidCertifier(source:string,control:IfcIoControl,input=new IfcExactSolidInput(source,control)){
 let box:ReturnType<typeof prepareIfcAuthoredClosedSolid>|undefined;
 let planar:ReturnType<typeof prepareIfcPlanarClosedSolid>|undefined;
 return async(item:bigint)=>{
  control.signal?.throwIfAborted();
  try{
   box??=prepareIfcAuthoredClosedSolid(source,control,input);
   return (await box)(item);
  }catch(error){
   control.signal?.throwIfAborted();
   if(!(error instanceof Error)||!error.message.startsWith("ifc.brep.closed-solid."))throw error;
   planar??=prepareIfcPlanarClosedSolid(source,control,input);
   return (await planar)(item);
  }
 };
}
