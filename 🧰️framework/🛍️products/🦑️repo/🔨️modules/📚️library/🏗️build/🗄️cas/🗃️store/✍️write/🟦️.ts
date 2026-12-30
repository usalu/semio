import {lstat,unlink} from "node:fs/promises";
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";

/** 🧷️ The one operation of an open file a chunk write needs: it answers how many of the offered bytes the system accepted. */
export type CasWriteHandleV1=Readonly<{write(bytes:Uint8Array,offset:number,length:number):Promise<Readonly<{bytesWritten:number}>>}>;

/** ✍️ Writes every byte of one chunk at the position of the file: the system may accept a part only (nearly full disk, a limit, a network volume), so the rest is offered again until none is left. A write that accepts nothing, or claims more than was offered, throws; an abort stops between two writes.
 * @see ./🧪️tests/🔣️.json
 * @see ./🧪️tests/🐍️.py */
export async function writeCasChunkV1(handle:CasWriteHandleV1,chunk:Uint8Array,signal?:AbortSignal):Promise<void>{
 for(let offset=0;offset<chunk.byteLength;){
  signal?.throwIfAborted();
  const offered=chunk.byteLength-offset,{bytesWritten}=await handle.write(chunk,offset,offered);
  if(!(bytesWritten>0&&bytesWritten<=offered))throw refuseBuildV1("failed","cas.write-made-no-progress",{offered});
  offset+=bytesWritten;
 }
}

/** 📏️ The last check before a written file takes its place in a store: it holds exactly the `size` bytes that were counted, else it is removed and the call throws. */
export async function requireCasWholeV1(path:string,size:number):Promise<void>{
 const held=(await lstat(path)).size;if(held===size)return;
 await unlink(path).catch(()=>undefined);
 throw refuseBuildV1("failed","cas.written-file-has-another-size",{held,size});
}
