import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createServer,type IncomingMessage,type ServerResponse} from "node:http";
import {ownedJoinedServeReceiptPluginV1,OWNED_JOINED_SERVE_NONCE_ENV_V1} from "../../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";
import {checkRetainedRendererJoinV1,retainedRendererJoinEnvironmentV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

const join={hubOrigin:"http://127.0.0.1:8123",secret:"a".repeat(32)};

test("the retained renderer gets only the canonical joined environment",()=>{
  expect(retainedRendererJoinEnvironmentV1(join)).toEqual({S_LOCAL_ONLY:"0",S_HUB_URL:join.hubOrigin,[OWNED_JOINED_SERVE_NONCE_ENV_V1]:join.secret});
  for(const hubOrigin of [join.hubOrigin+"/","http://localhost:8123","https://127.0.0.1:8123","http://127.0.0.1:8123?x=1"]){
    expect(()=>retainedRendererJoinEnvironmentV1({...join,hubOrigin})).toThrow();
  }
  expect(()=>retainedRendererJoinEnvironmentV1({...join,secret:"wrong"})).toThrow();
});

test("the same listener must prove its secret, exact Hub proxy and retained selection",async()=>{
  const db=new Database(":memory:");
  try{
    for(const row of fixture){
      const {accepted}=db.query("select ?1=?2 and ?3='s' and ?4='prototype' and ?5 as accepted").get(row.hub,join.hubOrigin,row.variant,row.profile,Number(row.matchingSecret)) as {accepted:number};
      expect(Boolean(accepted)).toBe(row.accepted);
      let middleware:((req:IncomingMessage,res:ServerResponse,next:()=>void)=>void)|undefined;
      const plugin=ownedJoinedServeReceiptPluginV1(row.matchingSecret?join.secret:"b".repeat(32),row.variant,"react",row.profile);
      plugin.configureServer({config:{server:{proxy:{"/_semio/hub":{target:row.hub}}}},middlewares:{use:handler=>{middleware=handler;}}});
      const listener=createServer((req,res)=>middleware!(req,res,()=>res.end()));
      try{
        await new Promise<void>((ready,failed)=>listener.once("error",failed).listen(0,"127.0.0.1",ready));
        const address=listener.address();
        if(!address||typeof address==="string")throw Error("Test loopback address missing");
        const check=checkRetainedRendererJoinV1(address.port,"s",join,AbortSignal.timeout(3000));
        if(accepted)await expect(check).resolves.toBeUndefined();
        else await expect(check).rejects.toThrow();
      }finally{
        listener.closeAllConnections();
        await new Promise<void>(closed=>listener.close(()=>closed()));
      }
    }
  }finally{db.close();}
});
