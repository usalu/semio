import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {createServer} from "node:http";
import Ajv from "ajv";
import schema from "../../../🔌️plugin/📦️reference/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️publication.json" with {type:"json"};
import {verifyManagedCadPublicationV1} from "./📜️publication.ts";

test("publication verification accepts exact independent cores and refuses changed served bytes",async()=>{
 const sha=(bytes:string)=>createHash("sha256").update(bytes).digest("hex"),raw=sha("raw component fixture"),receipt=JSON.stringify({pluginId:fixture.pluginId,profile:fixture.mode,wasmSha256:raw});let core=fixture.coreText;
 const reference={version:1,identity:"published",pluginId:fixture.pluginId,mode:fixture.mode,componentReceiptSha256:sha(receipt),rawComponentSha256:raw,cores:[{path:fixture.coreName,bytes:Buffer.byteLength(core),sha256:sha(core)}]};expect(new Ajv().validate(schema,reference)).toBe(true);
 const server=createServer((req,res)=>{res.statusCode=200;res.end(decodeURIComponent(req.url??"").endsWith("🧾️receipt.json")?receipt:core);});await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
 try{const address=server.address();if(!address||typeof address==="string")throw Error();const url=`http://127.0.0.1:${address.port}/`;expect(await verifyManagedCadPublicationV1(url,reference,new AbortController().signal)).toEqual(reference);core="changed";await expect(verifyManagedCadPublicationV1(url,reference,new AbortController().signal)).rejects.toThrow();await expect(verifyManagedCadPublicationV1(url,{...reference,pluginId:"other"},new AbortController().signal)).rejects.toThrow();}finally{server.close();}
});
