import {createHash} from "node:crypto";
/** 🧾️ Extracts only exact-document durability events decoded by the real worker codec. */
export function storedIdsV1(messages:readonly any[],documentId:string):Set<string>{
 const ids=new Set<string>();
 for(const row of messages){
  if(row?.kind!=="event"||row.documentId!==documentId||row.event?.kind!=="documentEditsStored")continue;
  if(!Array.isArray(row.event.ids)||!row.event.ids.every((id:unknown)=>typeof id==="string"&&id.length>0))throw Error("Malformed stored edit evidence");
  for(const id of row.event.ids)ids.add(id);
 }
 return ids;
}

/** 📍️ Selects the newest status for this exact document. */
export function latestStatusV1(messages:readonly any[],documentId:string):any|undefined{
 return messages.findLast(row=>row?.kind==="event"&&row.documentId===documentId&&row.event?.kind==="status")?.event;
}

type WireRow={direction:string;value:any};
type ReceiptStatus="applied"|"unavailable";

function* archiveReceipts(rows:readonly WireRow[],documentId:string,archiveDigest?:string):Generator<any>{
 const open=new Set<string>();
 for(const {direction,value} of rows){
  if(value?.documentId!==documentId||typeof value.clientInstanceId!=="string")continue;
  if(direction==="out"&&value.kind==="event"&&value.event?.kind==="documentArchiveReplaced"&&value.archiveNeedsEditProof===true&&Number.isSafeInteger(value.archiveReceiptId)){
   const archive=value.event.archive;
   if(archiveDigest===undefined||(archive instanceof Uint8Array&&createHash("sha256").update(archive).digest("hex")===archiveDigest))open.add(value.clientInstanceId+":"+value.archiveReceiptId);
  }
  if(direction==="in"&&value.kind==="document-archive-application-receipt"&&Number.isSafeInteger(value.receiptId)&&open.delete(value.clientInstanceId+":"+value.receiptId))yield value;
 }
}

/** 🧷️ Requires one paired applied receipt for every requested edit. */
export function trackedCoverageV1(rows:readonly WireRow[],documentId:string,ids:readonly string[],archiveDigest?:string):boolean{
 if(ids.length===0)return false;
 for(const receipt of archiveReceipts(rows,documentId,archiveDigest)){
  if(receipt.status!=="applied"||!Array.isArray(receipt.coveredLocalEditIds))continue;
  const covered=new Set(receipt.coveredLocalEditIds);
  if(ids.every(id=>covered.has(id)))return true;
 }
 return false;
}

/** 🧾️ Finds a receipt of the requested status for the exact published archive. */
export function trackedArchiveReceiptV1(rows:readonly WireRow[],documentId:string,archiveDigest?:string,status:ReceiptStatus="applied"):any|undefined{
 for(const receipt of archiveReceipts(rows,documentId,archiveDigest))if(receipt.status===status)return receipt;
 return undefined;
}
