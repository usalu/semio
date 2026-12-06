import type { NativeOwnerCapabilities } from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

/** 🏛️ Declares actual native resources granted to an owned build invocation. */
export interface NativeBuildCallerCapabilitiesV1 { readonly tool:string; readonly workspaceRoot:string; readonly codeRoot:string; readonly originalRoot?:string; readonly arguments:readonly string[]; readonly selection:readonly string[]; readonly buildMode:"prototype"|"release"; readonly native:Readonly<{artifactDirectory:string;transport:NativeOwnerCapabilities["transport"];child:NativeOwnerCapabilities["child"];network:NativeOwnerCapabilities["network"]}>; readonly launches:readonly (readonly string[])[]; readonly parentGraph?:ParentBuildGraphIdentityV1; readonly cargoInspectionGrant?:string }

/** 🧬️ The exact Graph snapshot and admission held while an orchestration Original was issued. */
export interface ParentBuildGraphIdentityV1 { readonly version:1; readonly path:string; readonly digest:string; readonly selectionDigest:string }
