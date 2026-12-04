import {test,expect} from "bun:test";
import {createServer} from "node:http";
import Ajv from "ajv";
import schema from "../../🔌️vite-plugins/🧾️serve-receipt/🔣️.json" with {type:"json"};
import fixture from "./🔣️holder.json" with {type:"json"};
import {ownedCadServeReceiptPluginV1,readOwnedCadServeReceiptV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";

test("owned CAD receipt refuses unrelated listeners and binds the real activation shape",async()=>{
 const plugin=ownedCadServeReceiptPluginV1(fixture.nonce,"react",fixture.activation);let middleware:any;plugin.configureServer({middlewares:{use:(handler:any)=>middleware=handler}});const server=createServer((req,res)=>middleware(req,res,()=>res.end("other")));await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
 try{const address=server.address();if(!address||typeof address==="string")throw Error();const base=`http://127.0.0.1:${address.port}/`,answer=await readOwnedCadServeReceiptV1(base,fixture.nonce);expect(new Ajv().validate(schema,answer)).toBe(true);expect(answer.sourceContentSha256).toBe(fixture.activation.plugins[0]!.sourceContentSha256);await expect(readOwnedCadServeReceiptV1(base,"f".repeat(32))).rejects.toThrow();expect(()=>ownedCadServeReceiptPluginV1(fixture.nonce,"react",{...fixture.activation,plugins:[]})).toThrow();}finally{server.close();}
 const other=createServer((_req,res)=>res.end("unrelated"));await new Promise<void>(done=>other.listen(0,"127.0.0.1",done));try{const address=other.address();if(!address||typeof address==="string")throw Error();await expect(readOwnedCadServeReceiptV1(`http://127.0.0.1:${address.port}/`,fixture.nonce)).rejects.toThrow();}finally{other.close();}
});
