import type {RemoteNativeSourceEvidenceV1} from "../🟦️.ts";

export const NATIVE_SOURCE_SIGNATURE_LABEL_V1="native-held-source-v1";
/** 🔏️ Binds the exact held evidence to the worker origin and operation in the fleet document domain. */
export const nativeSourceSignatureTextV1=(origin:string,operation:string,evidence:RemoteNativeSourceEvidenceV1):string=>JSON.stringify([origin,operation,evidence]);
