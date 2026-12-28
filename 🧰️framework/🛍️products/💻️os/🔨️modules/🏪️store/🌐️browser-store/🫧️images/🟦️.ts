import {storedChildren,type StoredLink} from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import {referenceLineLinks} from "../../👷️worker/🫧️blob-transfer/🟦️.ts";
import type {BrowserBlobStore} from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import {browserBlobHolderV1} from "../📚️library/🟦️.ts";

/** 🖼️ Pins every image and byte file the reference lines name, whole trees, under the document before its archive is written; answers their hashes and announces them first, so a page can still put them into a file when storage refuses. Nothing is released here: undo and older saves may still name a blob, so only a purged document lets go.
 * @see ../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts */
export async function keepBrowserImagesV1(blobs:Pick<BrowserBlobStore,"get"|"pin">,documentId:string,lines:readonly string[],signal?:AbortSignal,announce:(hashes:readonly string[])=>void=()=>{}):Promise<readonly string[]>{
 const pending:StoredLink[]=referenceLineLinks([...lines]),found=new Map<string,NonNullable<Awaited<ReturnType<BrowserBlobStore["get"]>>>>();
 while(pending.length){
  signal?.throwIfAborted();
  const link=pending.pop()!;
  if(found.has(link.hash))continue;
  const blob=await blobs.get(link.hash);
  if(blob===undefined)throw new Error(`browser image blob ${link.hash} is not on this device`);
  const children=storedChildren(link,blob.bytes);
  if(children===null)throw new Error(`browser image blob ${link.hash} is damaged`);
  found.set(link.hash,blob);pending.push(...children);
 }
 const kept=[...found.keys()].sort();
 announce(kept);
 for(const hash of kept)await blobs.pin(browserBlobHolderV1(documentId),[found.get(hash)!],signal?{signal}:{});
 return kept;
}
