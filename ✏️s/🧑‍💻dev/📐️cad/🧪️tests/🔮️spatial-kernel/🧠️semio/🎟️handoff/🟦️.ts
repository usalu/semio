import{basename,dirname,isAbsolute}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../📦️publication/🧬️schema.json" with{type:"json"};
export type SpatialSessionHandoffV1=Readonly<{version:1;entry:string;wasm:string;entryDigest:string;wasmDigest:string}>;
/** 🎟️ Reads the exact package coordinates supplied by the holding test owner; dependency-free so a Vitest config can load it without the session package. */
export function readSpatialSessionHandoffV1(raw:string|undefined):SpatialSessionHandoffV1{if(!raw)throw Error("Owned spatial session handoff required");const value=JSON.parse(raw);if(validateJsonSchemaSubset(schema,value).length||!isAbsolute(value.entry)||!isAbsolute(value.wasm)||dirname(value.entry)!==dirname(value.wasm)||basename(value.entry)!=="semio_session.js"||basename(value.wasm)!=="semio_session_bg.wasm")throw Error("Exact spatial session handoff required");return value as SpatialSessionHandoffV1;}
