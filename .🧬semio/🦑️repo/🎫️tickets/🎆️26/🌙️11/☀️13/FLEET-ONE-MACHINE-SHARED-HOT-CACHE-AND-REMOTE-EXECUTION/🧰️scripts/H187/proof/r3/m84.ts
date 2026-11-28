import {createHash} from "node:crypto";
import type {RemoteCacheStoreV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🟦️.ts";

/** 🧰️ Real entries for the tests of a remote cache store: an action result is the protobuf a build tool uploads (one output file per blob), the blobs are content-addressed puts, so a store, a collector and a verifier see what a server sees. */
export const sha256V1=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 📦️ A body stream of one chunk, as the store reads a put. */
export const bodyV1=(bytes:Uint8Array)=>(async function*(){yield bytes;})();

const varint=(value:number):number[]=>{const out:number[]=[];let rest=value;while(rest>=0x80){out.push((rest&0x7f)|0x80);rest=Math.floor(rest/0x80);}out.push(rest);return out;};

/** 🧾️ The action result bytes that name each blob as an output file `out/lib<n>.rlib`. */
export function actionResultOfV1(blobs:readonly Uint8Array[]):Uint8Array<ArrayBuffer>{
 const bytes:number[]=[];
 blobs.forEach((blob,index)=>{
  const text=new TextEncoder().encode(sha256V1(blob)),path=new TextEncoder().encode(`out/lib${index}.rlib`),digest=[0x0a,0x40,...text,0x10,...varint(blob.length)],entry=[0x0a,...varint(path.length),...path,0x12,...varint(digest.length),...digest];
  bytes.push(0x12,...varint(entry.length),...entry);
 });
 return new Uint8Array(bytes);
}

/** 📤️ Puts `count` distinct blobs and the action result naming them to the store (namespace `main`), and answers the key of the entry and the digests of its blobs. */
export async function publishEntryV1(store:RemoteCacheStoreV1,name:string,count:number=1):Promise<Readonly<{key:string;hashes:readonly string[]}>>{
 const blobs=Array.from({length:count},(_,index)=>new TextEncoder().encode(`${name}-${index}-`.repeat(30))),result=actionResultOfV1(blobs),key=sha256V1(new TextEncoder().encode("ac-"+name)),hashes=blobs.map(sha256V1);
 for(const [index,blob] of blobs.entries())await store.put("main","cas",hashes[index]!,bodyV1(blob),{mode:"content",verify:true,declaredLength:blob.length});
 await store.put("main","ac",key,bodyV1(result),{mode:"replace",declaredLength:result.length});
 return {key,hashes};
}
