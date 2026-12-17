import {createServer} from "node:http";
import {expect,test} from "vitest";
import Ajv from "ajv";
import {ensureDevServe} from "../../../🚀️local-hub/🏃️execution/🟦️.ts";
import schema from "../🔣️joined.json" with {type:"json"};
import fixture from "./🔣️joined.json" with {type:"json"};
import {ownedJoinedServeReceiptPluginV1,readOwnedJoinedServeReceiptV1} from "../🟦️.ts";

test("joined serve receipt binds the listener and resolved proxy",async()=>{
 const oracle=new Ajv().compile(schema);expect(oracle({...fixture.receipt,proof:fixture.proof})).toBe(true);for(const row of fixture.invalid)expect(oracle({...row,proof:fixture.proof})).toBe(false);
 const plugin=ownedJoinedServeReceiptPluginV1(fixture.nonce,fixture.receipt.variant,fixture.receipt.renderer,fixture.receipt.profile);let middleware:any;
 plugin.configureServer({config:{server:{proxy:{"/_semio/hub":{target:fixture.receipt.hubUrl}}}},middlewares:{use:(handler:any)=>middleware=handler}});
 const server=createServer((req,res)=>middleware(req,res,()=>res.end("other")));await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
 try{const address=server.address();if(!address||typeof address==="string")throw Error();const base=`http://127.0.0.1:${address.port}/`;const raw=await fetch(new URL("/__semio_owned_joined_serve_v1",base),{headers:{"x-semio-serve-challenge":fixture.challenge}});expect((await raw.json()).proof).toBe(fixture.proof);expect(await readOwnedJoinedServeReceiptV1(base,fixture.nonce)).toEqual(fixture.receipt);await expect(readOwnedJoinedServeReceiptV1(base,"f".repeat(32))).rejects.toThrow();expect(()=>plugin.configureServer({config:{server:{proxy:{"/_semio":{target:fixture.receipt.hubUrl}}}},middlewares:{use:()=>{}}})).toThrow();}finally{server.close();}
});


test("strict owner refuses an occupied listener without touching it",async()=>{
 let spawned=false,terminated=false,answered=false;
 const world={answers:async()=>{answered=true;return true},portInUse:async()=>true,spawnServe:()=>{spawned=true;return {pid:1,exited:()=>false}},terminate:()=>{terminated=true},now:()=>0,sleep:async()=>{}};
 await expect(ensureDevServe({repoRoot:process.cwd(),port:8124,hubUrl:fixture.receipt.hubUrl,strictJoined:true,world})).rejects.toThrow();
 expect({spawned,terminated,answered}).toEqual({spawned:false,terminated:false,answered:false});
});


test("strict owner challenges the spawned listener and stops its child",async()=>{
 const probe=createServer();await new Promise<void>(done=>probe.listen(0,"127.0.0.1",done));const address=probe.address();if(!address||typeof address==="string")throw Error();const port=address.port;await new Promise<void>(done=>probe.close(()=>done()));
 let server:ReturnType<typeof createServer>|undefined,terminated=false;
 const world={answers:async()=>true,portInUse:async()=>!!server?.listening,spawnServe:(request:any)=>{let middleware:any;ownedJoinedServeReceiptPluginV1(request.joinedReceiptNonce,request.variant,request.renderer,request.profile).configureServer({config:{server:{proxy:{"/_semio/hub":{target:request.hubUrl}}}},middlewares:{use:(handler:any)=>middleware=handler}});server=createServer((req,res)=>middleware(req,res,()=>res.end("other")));server.listen(port,"127.0.0.1");return {pid:1,exited:()=>false}},terminate:()=>{terminated=true;server?.close()},now:()=>Date.now(),sleep:(ms:number)=>new Promise<void>(done=>setTimeout(done,ms))};
 const owner=await ensureDevServe({repoRoot:process.cwd(),port,hubUrl:fixture.receipt.hubUrl,strictJoined:true,world,bootBoundMs:3000});expect(owner.reused).toBe(false);await owner.stop();expect(terminated).toBe(true);
});


test("forged and oversized listeners are refused",async()=>{
 let oversized=false;const server=createServer((req,res)=>{if(oversized){res.end("x".repeat(8192));return;}const challenge=req.headers["x-semio-serve-challenge"];res.end(JSON.stringify({...fixture.receipt,proof:String(challenge).padEnd(64,"0")}));});await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
 try{const address=server.address();if(!address||typeof address==="string")throw Error();const base=`http://127.0.0.1:${address.port}/`;await expect(readOwnedJoinedServeReceiptV1(base,fixture.nonce)).rejects.toThrow();oversized=true;await expect(readOwnedJoinedServeReceiptV1(base,fixture.nonce)).rejects.toThrow();}finally{server.close();}
});
