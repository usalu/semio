/** 📥️ The admitted claimed download format carried by a typed operation page. */
export const CLAIMED_DOWNLOAD_HANDLE = "semio-claimed-handle-v1";
export const CLAIMED_DOWNLOAD_MARKER_PREFIX = CLAIMED_DOWNLOAD_HANDLE + ":";
const U64_MAXIMUM = (1n << 64n) - 1n;

/** 🪪️ Decodes a claimed descriptor and binds its marker to the page's operation and generation. */
export function claimedDownloadMetadata(payload: Uint8Array, token: Readonly<{ operation: bigint; generation: bigint }>): Readonly<{ filename: string; mimeType: string; data: string; encoding: string; maximumBytes: number }> | null {
 if(payload.byteLength>65536)throw Error("claimed-download-invalid-admission");
 const value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(payload));
 if(!Array.isArray(value)||value.length!==4||typeof value[0]!=="string"||typeof value[1]!=="string"||!Number.isSafeInteger(value[3])||value[3]<0)throw Error("claimed-download-invalid-admission");
 if(value[2]===null||value[2]==="base64"||value[2]==="identity")return null;
 if(value[2]!==CLAIMED_DOWNLOAD_HANDLE||value[0].length===0||value[1].length===0||value[3]<1||value[3]>65536||typeof token.operation!=="bigint"||typeof token.generation!=="bigint"||token.operation<=0n||token.operation>U64_MAXIMUM||token.generation<0n||token.generation>U64_MAXIMUM)throw Error("claimed-download-invalid-admission");
 return {filename:value[0],mimeType:value[1],data:token.operation.toString(),encoding:CLAIMED_DOWNLOAD_MARKER_PREFIX+token.generation+":"+value[3],maximumBytes:value[3]};
}

/** 🪪️ Requires a claimed descriptor and binds its marker to the page's operation and generation. */
export function parseClaimedDownloadMetadata(payload: Uint8Array, token: Readonly<{ operation: bigint; generation: bigint }>): NonNullable<ReturnType<typeof claimedDownloadMetadata>> {
 const result=claimedDownloadMetadata(payload,token);if(result===null)throw Error("claimed-download-invalid-admission");return result;
}
