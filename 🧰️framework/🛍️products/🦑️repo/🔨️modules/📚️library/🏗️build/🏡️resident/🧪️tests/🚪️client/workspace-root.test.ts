import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createServer,type Server} from "node:net";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {connectHostV1,requestHostStatusV1,holdHostV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {createFrameDecoderV1,encodeFrameV1} from "../../📨️protocol/🟨️.mjs";
import fixture from "./workspace-root.json" with {type:"json"};

test("host clients use the requested checkout rather than the calling directory",async()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["root","expected"],additionalProperties:false,properties:{root:{enum:["live","overlay"]},expected:{enum:["live","overlay"]}}}}}},db=new Database(":memory:"),original=process.cwd(),sandbox=mkdtempSync(join(tmpdir(),"graph-root-")),servers:Server[]=[],sockets=new Set<any>(),seen:string[]=[];
 const roots={live:join(sandbox,"live"),overlay:join(sandbox,"overlay")},implementation="a".repeat(64),environment={XDG_RUNTIME_DIR:".",LOCALAPPDATA:sandbox};
 try{
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  for(const root of Object.values(roots))mkdirSync(join(root,".🧬semio"),{recursive:true});
  process.chdir(roots.live);
  for(const [name,root] of Object.entries(roots)){
   const runtime=hostEndpointsV1(implementation,environment,process.platform,undefined,root);mkdirSync(runtime.directory,{recursive:true});
   const server=createServer(socket=>{sockets.add(socket);socket.on("close",()=>sockets.delete(socket));seen.push(name);const decoder=createFrameDecoderV1({maximumFrameBytes:1<<20,onFrame:(frame:any)=>{if(frame.t==="host-status")socket.write(encodeFrameV1({t:"service-status",id:frame.id,pid:name==="live"?11:22}));},onError:()=>{socket.destroy();}});socket.on("data",data=>decoder.push(data));});servers.push(server);await new Promise<void>((resolve,reject)=>{server.once("error",reject);server.listen(runtime.endpoint,()=>resolve());});
  }
  for(const row of fixture.cases){const root=roots[row.root as keyof typeof roots],expected=db.query("select case when ?1=?2 then 'live' else 'overlay' end").values(root,roots.live)[0]![0] as string;expect(expected).toBe(row.expected);const result=await connectHostV1({implementation,root,environment});expect(result.runtime.identity.root).toBe(root);expect(seen.at(-1)).toBe(expected);result.socket.destroy();const status=await requestHostStatusV1({implementation,root,environment});expect(status?.pid).toBe(expected==="live"?11:22);const release=await holdHostV1({implementation,root,environment});await new Promise(resolve=>setTimeout(resolve,10));expect(seen.at(-1)).toBe(expected);await release();}
  expect(hostEndpointsV1(implementation,environment,process.platform,undefined,roots.live).tag).not.toBe(hostEndpointsV1(implementation,environment,process.platform,undefined,roots.overlay).tag);
 }finally{for(const socket of sockets)socket.destroy();for(const server of servers)await new Promise<void>(resolve=>server.close(()=>resolve()));process.chdir(original);rmSync(sandbox,{recursive:true,force:true});db.close();}
});
