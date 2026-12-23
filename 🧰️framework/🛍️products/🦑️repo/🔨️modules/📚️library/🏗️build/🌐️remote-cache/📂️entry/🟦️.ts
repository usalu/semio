import {readFile} from "node:fs/promises";
import {readCasPackedV1} from "../../🗄️cas/🗜️packed/🟦️.ts";

/** 📏️ Values up to this size are read whole before the response head is decided (256 KiB: the action results and the small blobs that are most of the requests; every request in flight holds its value in memory until the socket took it, and a ceiling of 614 requests of 4 MiB each held 2.4 GiB of garbage the runtime kept as footprint, measured 12/06: heap 0.6 to 3.9 GiB every 30 s, footprint 5.9 to 7.2 GiB). Larger values stream from the file with the back-pressure of the socket. */
export const REMOTE_CACHE_EAGER_BYTES_V1=256*1024;

/** 📂️ Reads a stored value before the response head is decided, so a collector that removes the file afterwards cannot tear the answer (the reader gets the whole value) and a value removed before the read is a miss (`undefined`), never an error or a part. Values larger than the limit answer `"lazy"`: the caller streams them from the path and a value removed before the stream opens ends the transfer, which the client sees as a failed read and handles as a miss; nothing partial is ever taken for a hit. */
export async function readRemoteCacheEntryV1(path:string,size:number,packed:boolean=false,limit:number=REMOTE_CACHE_EAGER_BYTES_V1):Promise<Uint8Array<ArrayBuffer>|"lazy"|undefined>{
 if(size===0)return new Uint8Array(0);
 if(size>limit)return "lazy";
 try{return packed?await readCasPackedV1(path):await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
}
