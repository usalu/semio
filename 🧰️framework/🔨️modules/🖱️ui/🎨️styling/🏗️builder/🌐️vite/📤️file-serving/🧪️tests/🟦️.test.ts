import { test, expect } from "bun:test";
import { createServer, request } from "node:http";
import { openSync, fstatSync, mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import fixture from "./🧫️fixtures/🔣️.json";
import { serveFileWithValidatorsV1 } from "../🟦️.ts";

test("remote large wasm negotiates streaming representations and validators", async () => {
 const dir=mkdtempSync(join(tmpdir(),"semio-wgpu-gzip-")); const file=join(dir,"asset.wasm");const body=Buffer.alloc(1024*1024,65);writeFileSync(file,body);
 let peer="192.0.2.1",lastFd=-1,deny=false,broken=false,enabled=true,target=file;
 const server=createServer((req,res)=>{Object.defineProperty(req.socket,"remoteAddress",{value:peer,configurable:true});serveFileWithValidatorsV1(req,res,target,"application/wasm",()=>{if(deny)return undefined;return lastFd=openSync(target,broken?"a":"r")},{remoteWasmGzip:enabled})});
 await new Promise<void>(r=>server.listen(0,"127.0.0.1",r));const address=server.address();if(!address||typeof address==="string")throw Error("missing port");
 const waitClosed=async()=>{for(let i=0;i<100;i++){try{fstatSync(lastFd)}catch{return}await new Promise(r=>setTimeout(r,10))}throw Error("captured file remained open")};
 const get=(headers:Record<string,string>={},method="GET")=>new Promise<{status:number,headers:Record<string,any>,body:Buffer}>((resolve,reject)=>{const req=request({host:"127.0.0.1",port:address.port,path:"/asset.wasm",headers,method},res=>{const chunks:Buffer[]=[];res.on("data",c=>chunks.push(c));res.on("end",()=>resolve({status:res.statusCode!,headers:res.headers,body:Buffer.concat(chunks)}));res.on("error",reject)});req.on("error",reject);req.end()});
 try{
  for(const row of fixture.cases){peer=row.peer;const result=await get({"accept-encoding":row.accept});expect(result.status).toBe(200);expect(result.headers.vary).toContain("Accept-Encoding");expect(result.headers["content-encoding"]==="gzip").toBe(row.gzip);expect(row.gzip?gunzipSync(result.body):result.body).toEqual(body);expect(result.headers["content-length"]===undefined).toBe(row.gzip)}
  peer="192.0.2.1";const raw=await get(),gz=await get({"accept-encoding":"gzip"});expect(gz.headers.etag).not.toBe(raw.headers.etag);expect((await get({"accept-encoding":"gzip","if-modified-since":raw.headers["last-modified"]})).status).toBe(200);expect((await get({"accept-encoding":"gzip","if-none-match":raw.headers.etag})).status).toBe(200);const hit=await get({"accept-encoding":"gzip","if-none-match":gz.headers.etag});expect(hit.status).toBe(304);expect(hit.headers.vary).toContain("Accept-Encoding");expect(hit.body.length).toBe(0);const head=await get({"accept-encoding":"gzip"},"HEAD");expect(head.headers["content-encoding"]).toBe("gzip");expect(head.headers.etag).toBe(gz.headers.etag);expect(head.headers["content-length"]).toBeUndefined();expect(head.body.length).toBe(0);
  const rawHit=await get({"if-none-match":raw.headers.etag});expect(rawHit.status).toBe(304);expect(rawHit.headers.vary).toContain("Accept-Encoding");enabled=false;const standard=await get({"accept-encoding":"gzip"});expect(standard.headers["content-encoding"]).toBeUndefined();expect(standard.headers.vary).toBeUndefined();enabled=true;target=join(dir,"small.wasm");writeFileSync(target,"small");expect((await get({"accept-encoding":"gzip"})).headers["content-encoding"]).toBeUndefined();target=join(dir,"large.js");writeFileSync(target,body);expect((await get({"accept-encoding":"gzip"})).headers["content-encoding"]).toBeUndefined();target=file;
  deny=true;expect((await get({"accept-encoding":"gzip"})).status).toBe(404);deny=false;
  broken=true;await new Promise<void>(resolve=>{const req=request({host:"127.0.0.1",port:address.port,path:"/asset.wasm",headers:{"accept-encoding":"gzip"}},res=>{res.resume();res.on("close",resolve)});req.on("error",()=>resolve());req.end()});await waitClosed();broken=false;
  await new Promise<void>((resolve,reject)=>{const req=request({host:"127.0.0.1",port:address.port,path:"/asset.wasm",headers:{"accept-encoding":"gzip"}},res=>{res.once("data",()=>{res.destroy();resolve()});res.on("error",()=>{})});req.on("error",reject);req.end()});await waitClosed();
 }finally{await new Promise<void>(r=>server.close(()=>r()));rmSync(dir,{recursive:true,force:true})}
});
