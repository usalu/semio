//! 🪪️ Closed non-secret retained Hub ready receipt.
import {isAbsolute} from "node:path";

export type RetainedHubReadyReceiptV1=Readonly<{version:1;pid:number;runId:string;sourceDigest:string;origin:string;binaryPath:string;dataRoot:string}>;
export const RETAINED_HUB_READY_PREFIX_V1="[dev-local-hub] owned ready ";

/** 🛂️ Accepts only bounded loopback, process and path identity data, never credentials. */
export function readRetainedHubReadyReceiptV1(value:unknown):RetainedHubReadyReceiptV1 {
 if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Exact retained Hub ready receipt required");
 const row=value as Record<string,unknown>;
 if(Object.keys(row).sort().join(",")!=="binaryPath,dataRoot,origin,pid,runId,sourceDigest,version"||row.version!==1||!Number.isSafeInteger(row.pid)||Number(row.pid)<2||typeof row.runId!=="string"||!/^[0-9a-f]{32}$/u.test(row.runId)||typeof row.sourceDigest!=="string"||!/^[0-9a-f]{64}$/u.test(row.sourceDigest)||typeof row.origin!=="string"||!/^http:\/\/127\.0\.0\.1:(?:[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]|6553[0-5])$/u.test(row.origin)||typeof row.binaryPath!=="string"||!isAbsolute(row.binaryPath)||row.binaryPath.length>256||/[\u0000-\u001f\u007f]/u.test(row.binaryPath)||typeof row.dataRoot!=="string"||!isAbsolute(row.dataRoot)||row.dataRoot.length>256||/[\u0000-\u001f\u007f]/u.test(row.dataRoot))throw Error("Invalid retained Hub ready receipt");
 return Object.freeze({version:1,pid:row.pid as number,runId:row.runId,sourceDigest:row.sourceDigest,origin:row.origin,binaryPath:row.binaryPath,dataRoot:row.dataRoot});
}
