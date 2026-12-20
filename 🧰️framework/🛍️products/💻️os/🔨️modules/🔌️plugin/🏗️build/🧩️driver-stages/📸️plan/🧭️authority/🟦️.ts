import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requirePreparedComponentCutV1,requirePreparedComponentCutPlanV1,requirePreparedComponentCutDeclarationV1,type PreparedComponentCutV1} from "../✅️held/🟦️.ts";
import {requireRetainedComponentClaimV1,requireRetainedComponentClaimPlanV1,requireRetainedComponentClaimDeclarationV1,requireRetainedComponentFactoryClaimV1,requireRetainedComponentFactoryClaimPlanV1,requireRetainedComponentFactoryClaimDeclarationV1,type RetainedComponentClaimV1,type RetainedComponentFactoryClaimV1} from "../🔏️retained/🟦️.ts";

export type ComponentSourceAuthorityV1=Readonly<{preparedCut?:PreparedComponentCutV1;retainedClaim?:RetainedComponentClaimV1;retainedFactoryClaim?:RetainedComponentFactoryClaimV1}>;
function requireExclusiveComponentSourceV1(value:ComponentSourceAuthorityV1):void{
 if([value.preparedCut,value.retainedClaim,value.retainedFactoryClaim].filter(claim=>claim!==undefined).length>1)throw Error("One component source authority required");
}

/** 🧭️ Borrows exactly one live component source authority, or the ordinary live source. */
export function requireComponentSourceV1(value:ComponentSourceAuthorityV1,invocation:ScriptInvocation,control:ResourceLeaseControl){
 requireExclusiveComponentSourceV1(value);
 if(value.retainedFactoryClaim!==undefined)return requireRetainedComponentFactoryClaimV1(value.retainedFactoryClaim,invocation,control);
 return value.preparedCut!==undefined?requirePreparedComponentCutV1(value.preparedCut,invocation,control):value.retainedClaim!==undefined?requireRetainedComponentClaimV1(value.retainedClaim,invocation,control):undefined;
}
/** 🎯️ Requires the selected plan from the same live component source authority. */
export function requireComponentSourcePlanV1(value:ComponentSourceAuthorityV1,invocation:ScriptInvocation,control:ResourceLeaseControl,pluginIds:ReadonlySet<string>){
 requireExclusiveComponentSourceV1(value);
 if(value.retainedFactoryClaim!==undefined)return requireRetainedComponentFactoryClaimPlanV1(value.retainedFactoryClaim,invocation,control,pluginIds);
 return value.preparedCut!==undefined?requirePreparedComponentCutPlanV1(value.preparedCut,invocation,control,pluginIds):value.retainedClaim!==undefined?requireRetainedComponentClaimPlanV1(value.retainedClaim,invocation,control,pluginIds):undefined;
}
/** 📋️ Requires a declared component under the same live source authority. */
export function requireComponentSourceDeclarationV1(value:ComponentSourceAuthorityV1,invocation:ScriptInvocation,control:ResourceLeaseControl,manifest:string,packageName:string):void{
 requireExclusiveComponentSourceV1(value);
 if(value.preparedCut!==undefined)requirePreparedComponentCutDeclarationV1(value.preparedCut,invocation,control,manifest,packageName);
 if(value.retainedClaim!==undefined)requireRetainedComponentClaimDeclarationV1(value.retainedClaim,invocation,control,manifest,packageName);
 if(value.retainedFactoryClaim!==undefined)requireRetainedComponentFactoryClaimDeclarationV1(value.retainedFactoryClaim,invocation,control,manifest,packageName);
}

/** 🛂️ Restricts retained component production to its issued release model and emitter pair. */
export function requireRetainedComponentBuildV1(input:Readonly<{retained:boolean;factory?:boolean;emitter:boolean;mode:string;facet:string;emitterHeld:boolean;emitterPin:boolean}>):void{
 const allowedFacet=input.facet==="model"||input.factory&&input.facet==="browser";
 if(input.retained&&(input.mode!=="release"||!allowedFacet||!input.emitter||input.emitterHeld||input.emitterPin))throw Error("Retained release model and emitter required");
 if(!input.retained&&(input.emitter||input.factory))throw Error("Retained component claim required for emitter or factory");
}
