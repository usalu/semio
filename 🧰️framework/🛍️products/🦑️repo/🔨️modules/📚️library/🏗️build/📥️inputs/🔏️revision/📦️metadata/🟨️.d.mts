/** 📦️ The closed wire of one compiler-captured metadata value: its gzip-base64 bytes, the expanded byte count and the format version. */
export type CapturedMetadataWireV1=Readonly<{encoding:"gzip-base64";version:1;bytes:number;data:string}>;
/** 📦️ Compresses one bounded compiler-captured metadata value for the sealed bundle. */
export function encodeCapturedMetadataV1(value:unknown):CapturedMetadataWireV1;
/** 🔓️ Reads only a closed bounded gzip wire or a loader-owned object; `undefined` stays `undefined`. */
export function decodeCapturedMetadataV1(value:unknown):unknown;
