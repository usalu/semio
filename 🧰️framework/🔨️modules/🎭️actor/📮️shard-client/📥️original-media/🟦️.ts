/** 🪪️ Identifies one issued guest loan and exact Original media crossing. */
export type OriginalMediaAckIdentity = Readonly<{
  loan: Readonly<{operationId:string;generation:string;instanceId:number;documentId:string;baseRevision:string}>;
  owner:bigint;seq:bigint;kind:number;extent:number;phase:"begin"|"page"|"complete"|"cancel";pageIndex?:number;
}>;
const record=(value:unknown):Record<string,unknown>|undefined=>value!==null&&typeof value==="object"&&!Array.isArray(value)?value as Record<string,unknown>:undefined;
/** 🧾️ Reads only a receipt for the exact issued loan and step. */
export function readOriginalMediaAck(status:unknown,expected:OriginalMediaAckIdentity):"retry"|"pending"|"accepted"|"stale"|"refused"|undefined{
 const variant=record(status);if(variant?.tag!=="original-media-ack")return undefined;const ack=record(variant.val),loan=record(ack?.loan),identity=expected.loan;
 if(!ack||!loan||loan.operationId!==identity.operationId||loan.generation!==identity.generation||loan.instanceId!==identity.instanceId||loan.documentId!==identity.documentId||loan.baseRevision!==identity.baseRevision||ack.owner!==expected.owner||ack.seq!==expected.seq||ack.kind!==expected.kind||ack.extent!==expected.extent||ack.phase!==expected.phase||(ack.pageIndex??undefined)!==expected.pageIndex)throw Error("original-media.foreign-ack");
 const result=ack.result;if(result==="retry"||result==="pending"||result==="accepted"||result==="stale"||result==="refused")return result;throw Error("original-media.invalid-ack");
}
