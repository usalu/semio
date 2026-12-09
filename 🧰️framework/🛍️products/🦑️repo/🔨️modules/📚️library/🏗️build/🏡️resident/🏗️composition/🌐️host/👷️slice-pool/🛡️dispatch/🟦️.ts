import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};

/** 🛡️ Binds a private overlay mode to the worker backend and pinned implementation before dispatch. */
export function bindSliceWorkerModeV1(request:unknown,identity:{backend:string;implementation:string}):"normal"|"overlay-only"{
 if(request===undefined)return "normal";
 if(validateJsonSchemaSubset(schema,request).length||!request||typeof request!=="object")throw refuseBuildV1("invalid","resident.invalid-slice-worker-read-mode");
 const mode=request as{backend:string;implementation:string};if(mode.backend!==identity.backend||mode.implementation!==identity.implementation)throw refuseBuildV1("invalid","resident.slice-worker-identity-mismatch");
 return "overlay-only";
}

/** 🚧️ Refuses private dispatch until an independent funded worker and view handoff exist. */
export function requireSliceWorkerDispatchV1(mode:"normal"|"overlay-only"):void{
 if(mode==="overlay-only")throw Object.assign(refuseBuildV1("invalid","resident.independent-selected-overlay-dispatch-is-not-enabled"),{code:"SLICE_OVERLAY_DISPATCH_UNAVAILABLE"});
}

/** 🫧️ Omits sealed-generation authority from every ephemeral worker answer. */
export function sliceWorkerReplyV1(mode:"normal"|"overlay-only",slice:{graph:unknown;stats?:unknown},sealed?:()=>string|undefined){
 return{type:"done" as const,graph:slice.graph,...mode==="normal"&&sealed?{generationPin:sealed()}:{} ,...slice.stats===undefined?{}:{stats:slice.stats}};
}
