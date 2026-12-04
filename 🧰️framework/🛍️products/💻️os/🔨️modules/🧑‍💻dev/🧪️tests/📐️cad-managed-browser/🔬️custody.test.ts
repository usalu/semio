import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {createServer} from "node:http";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv/dist/2020";
import fixture from "./🔣️publication.json" with {type:"json"};
import cases from "./🔣️custody.json" with {type:"json"};
import schema from "./🔣️custody.schema.json" with {type:"json"};
import {readOwnedCadServeReceiptV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";
import {completeManagedCadPublicationV1,verifyManagedCadPublicationV1} from "./📜️publication.ts";

test("same owner and issued publication remain valid after bilingual actions",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const sha=(value:string)=>createHash("sha256").update(value).digest("hex"),raw=sha("raw"),nonce="0".repeat(32),baseReceipt=JSON.stringify({pluginId:"cad",profile:"prototype",wasmSha256:raw});
 using db=new Database(":memory:");
 for(const row of cases){
  const expected=db.query("select ? = 'none' as value").get(row.change) as {value:number};expect(Boolean(expected.value)).toBe(row.pass);
  let core=fixture.coreText,receipt=baseReceipt,owner="a".repeat(64),requests=0;
  const reference={version:1,identity:"published",pluginId:"cad",mode:"prototype",componentReceiptSha256:sha(receipt),rawComponentSha256:raw,cores:[{path:fixture.coreName,bytes:Buffer.byteLength(core),sha256:sha(core)}]};
  const server=createServer((req,res)=>{requests++;const path=decodeURIComponent(req.url??"");if(path==="/__semio_owned_cad_serve_v1"){if(req.headers["x-semio-serve-challenge"]!==nonce){res.statusCode=404;res.end();return;}res.end(JSON.stringify({version:1,variant:"cad",renderer:"react",profile:"prototype",pluginId:"cad",artifactSha256:owner,sourceContentSha256:"b".repeat(64)}));return;}res.end(path.endsWith("🧾️receipt.json")?receipt:core);});
  await new Promise<void>(done=>server.listen(0,"127.0.0.1",done));
  try{
   const address=server.address();if(!address||typeof address==="string")throw Error();const url=`http://127.0.0.1:${address.port}/`,signal=new AbortController().signal,holder=await readOwnedCadServeReceiptV1(url,nonce);
   await verifyManagedCadPublicationV1(url,reference,signal);
   if(row.change==="core")core="changed";if(row.change==="receipt")receipt=receipt+" ";if(row.change==="owner")owner="c".repeat(64);
   const result=completeManagedCadPublicationV1(url,nonce,holder,reference,signal);
   if(row.pass)await expect(result).resolves.toBeUndefined();else await expect(result).rejects.toThrow();
   expect(requests).toBeGreaterThanOrEqual(4);
  }finally{server.close();}
 }
});

test("platform journey rechecks after both locale contexts before stopping its one server",()=>{
 const source=readFileSync(join(import.meta.dir,"🟦️.ts"),"utf8"),loop=source.indexOf("for(const row of fixture.languages)"),closed=source.indexOf("}finally{await context.close();}",loop),checked=source.indexOf("await completeManagedCadPublicationV1(serve.url,nonce,holder,reference,signal)",closed),stop=source.indexOf("await serve.stop()",checked);
 expect(loop).toBeGreaterThan(-1);expect(closed).toBeGreaterThan(loop);expect(checked).toBeGreaterThan(closed);expect(stop).toBeGreaterThan(checked);
});
