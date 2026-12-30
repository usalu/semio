/** 🔐 Bounded SHA-256 identity of the exact UTF-8 STEP text owned by a preview request. */
export const IFC_SOURCE_IDENTITY_MAX_UNITS=500_000;
export async function ifcSourceIdentity(source:string,signal?:AbortSignal):Promise<string>{if(typeof source!=="string"||source.length>IFC_SOURCE_IDENTITY_MAX_UNITS)throw new RangeError("IFC source identity limit");signal?.throwIfAborted();const bytes=new TextEncoder().encode(source),digest=await crypto.subtle.digest("SHA-256",bytes);signal?.throwIfAborted();return Array.from(new Uint8Array(digest),n=>n.toString(16).padStart(2,"0")).join("");}
