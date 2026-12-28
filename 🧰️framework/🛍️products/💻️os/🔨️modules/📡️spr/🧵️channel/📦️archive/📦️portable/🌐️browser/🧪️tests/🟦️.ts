import { expect,test,spyOn } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { BYTE_CONTENT_TREE } from "../../../../../../🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { openPortableArchiveBlobV1,stagePortableArchiveBlobV1,portableBlobSourceV1 } from "../🟦️.ts";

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


test("cancelled archive open settles while its Blob page is still pending",async()=>{
 const fixture=(await import("./cancellation.json")).default,started=Promise.withResolvers<void>(),read=Promise.withResolvers<ArrayBuffer>(),controller=new AbortController();
 const stopped=new DOMException("archive cancelled","AbortError");
 const added=spyOn(controller.signal,"addEventListener"),removed=spyOn(controller.signal,"removeEventListener");
 const blob={size:fixture.headerBytes,slice:()=>({arrayBuffer:()=>{started.resolve();return read.promise;}})} as unknown as Blob;
 const outcome=openPortableArchiveBlobV1(blob,{signal:controller.signal}).then(()=>null,error=>error);
 await started.promise;controller.abort(stopped);
 let timer:ReturnType<typeof setTimeout>|undefined;
 const first=await Promise.race([outcome,new Promise(resolve=>{timer=setTimeout(()=>resolve("still waiting"),fixture.deadlineMs);})]);
 if(timer!==undefined)clearTimeout(timer);
 read.reject(new Error("late page failure"));
 await outcome;
 expect(first).toBe(stopped);expect(added).toHaveBeenCalledTimes(1);expect(removed).toHaveBeenCalledTimes(1);
 added.mockRestore();removed.mockRestore();
});

test("successful Blob page reads preserve exact bytes and retire the abort listener",async()=>{
 const bytes=Uint8Array.from([0,5,50,128,255]),blob=new Blob([bytes]),controller=new AbortController();
 const added=spyOn(controller.signal,"addEventListener"),removed=spyOn(controller.signal,"removeEventListener");
 const page=await portableBlobSourceV1(blob).read(1,3,controller.signal);
 expect(page).toEqual(new Uint8Array(Buffer.from(bytes).subarray(1,4)));
 expect(sha256(page)).toEqual(sha256(Uint8Array.from([5,50,128])));
 expect(added).toHaveBeenCalledTimes(1);expect(removed).toHaveBeenCalledTimes(1);
 controller.abort();expect(page).toEqual(Uint8Array.from([5,50,128]));
 added.mockRestore();removed.mockRestore();
});

test("cancellation before the scheduled page read starts never calls Blob.slice",async()=>{
 let slices=0;const controller=new AbortController(),stopped=new DOMException("stop","AbortError");
 const blob={size:16,slice:()=>{slices++;return new Blob();}} as unknown as Blob;
 const pending=portableBlobSourceV1(blob).read(0,8,controller.signal);controller.abort(stopped);
 await expect(pending).rejects.toBe(stopped);expect(slices).toBe(0);
});

test("an interrupted Blob page preserves a null abort reason",async()=>{
 const started=Promise.withResolvers<void>(),read=Promise.withResolvers<ArrayBuffer>(),controller=new AbortController();
 const blob={size:8,slice:()=>({arrayBuffer:()=>{started.resolve();return read.promise;}})} as unknown as Blob;
 const outcome=portableBlobSourceV1(blob).read(0,8,controller.signal).then(value=>({value}),reason=>({reason}));
 await started.promise;controller.abort(null);
 try { expect(await outcome).toEqual({reason:null}); }
 finally { read.resolve(new ArrayBuffer(8)); }
});
