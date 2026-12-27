import { expect,test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { BYTE_CONTENT_TREE } from "../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1,stagePortableArchiveBlobV1 } from "../🟦️.ts";

test("portable Blob round trips canonical archive and rejects unreferenced content",async()=>{
 const signal=new AbortController().signal,bytes=encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[2],members:[]});
 const blob=await stagePortableArchiveBlobV1(bytes,[],BYTE_CONTENT_TREE,async()=>undefined,{signal});
 const wire=new Uint8Array(await blob.arrayBuffer());expect(new TextDecoder().decode(wire.slice(0,8))).toBe("SEMIOAP1");
 expect(Number(new DataView(wire.buffer).getBigUint64(8))).toBe(bytes.length);
 const opened=await openPortableArchiveBlobV1(blob,{signal});expect(opened.archive).toEqual(bytes);
 await opened.restore([],BYTE_CONTENT_TREE,{put:async()=>{},get:async()=>undefined},signal);
 const corrupt=new Blob([wire,new Uint8Array([0])]);const extra=await openPortableArchiveBlobV1(corrupt,{signal});
 await expect(extra.restore([],BYTE_CONTENT_TREE,{put:async()=>{},get:async()=>undefined},signal)).rejects.toThrow("Unreferenced");
});


test("a 367772-byte tree survives a portable archive roundtrip",async()=>{
 const {writeByteFile,readByteFile,byteLink}=await import("../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts"),signal=new AbortController().signal;
 const content=Uint8Array.from({length:367772},(_,i)=>(i*31+7)%256),source=new Map<string,Uint8Array>(),restored=new Map<string,Uint8Array>();
 const reference=await writeByteFile(content.length,async(from,to)=>content.slice(from,to),async rows=>{for(const row of rows)source.set(row.hash,row.bytes.slice());},{signal});
 const roots=[byteLink(reference)!],archive=encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[2],members:[]});
 const blob=await stagePortableArchiveBlobV1(archive,roots,BYTE_CONTENT_TREE,async link=>source.get(link.hash),{signal});
 const opened=await openPortableArchiveBlobV1(blob,{signal});
 await opened.restore(roots,BYTE_CONTENT_TREE,{put:async(hash,bytes)=>{restored.set(hash,bytes);},get:async hash=>restored.get(hash)},signal);
 expect(await readByteFile(reference,async hash=>restored.get(hash),{signal})).toEqual(content);
});
