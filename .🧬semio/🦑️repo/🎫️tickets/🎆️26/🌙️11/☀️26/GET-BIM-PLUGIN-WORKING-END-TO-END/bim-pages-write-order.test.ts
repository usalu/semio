import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
import Ajv from "ajv";
import cases from "./bim-pages-write-order.vectors.json";
import schema from "./bim-pages-write-order.schema.json";

const path=fileURLToPath(new URL("./site/storage-worker.ts",import.meta.url));
const built=await Bun.build({
  entrypoints:[path],target:"browser",format:"iife",define:{SEMIO_RELEASE:JSON.stringify({trees:[],large:{}})},
  plugins:[{name:"unused-blob-hash",setup(b){
    b.onResolve({filter:/^semio:blake3$/},()=>({path:"hash",namespace:"stub"}));
    b.onLoad({filter:/.*/,namespace:"stub"},()=>({contents:'export const blake3Hex = () => "";',loader:"js"}));
  }}],
});
const js=await built.outputs[0]!.text();

function service() {
  type Record={bytes:ArrayBuffer;changedAtMs:number;version?:number};
  type Query={result?:Record;onsuccess?:()=>void};
  type Slot={oncomplete?:()=>void;onabort?:()=>void;onerror?:()=>void};
  type Open={result:unknown;onsuccess?:()=>void};
  const records = new Map<string,Record>();
  function createDb() {
    let closed=false;
    return {
    onversionchange: undefined as (()=>void) | undefined,
    close(){closed=true;},
    transaction(){
      if(closed)throw new DOMException("Database closed","InvalidStateError");
      const tx:Slot&{objectStore():unknown}={objectStore:()=>({
        get(key:string){
          const query:Query={};
          queueMicrotask(()=>{
            query.result=records.get(key);
            query.onsuccess?.();
            queueMicrotask(()=>tx.oncomplete?.());
          });
          return query;
        },
        put(record:Record,key:string){records.set(key,record);},
      })};
      return tx;
    },
    };
  }
  let db=createDb();
  const handlers=new Map();
  vm.runInNewContext(js,{
    addEventListener:(type:string,handler:unknown)=>handlers.set(type,handler),
    location:{origin:"http://bim.test"},
    indexedDB:{open(){db=createDb();const req:Open={result:db};queueMicrotask(()=>req.onsuccess?.());return req;}},
    Response,Request,Headers,ReadableStream,TransformStream,AbortController,URL,crypto,setTimeout,clearTimeout,ArrayBuffer,
  });
  const url="http://bim.test/semio-backbone?uri=urn%3Abim&documentId=plan";
  const send=(clientId:string,method:string,body?:string|Promise<ArrayBuffer>)=>{
    const request=new Request(url,{method,body:typeof body==="string"?body:undefined});
    let started:Promise<void>|undefined;
    if (typeof body==="object") {
      const reading=Promise.withResolvers<void>();
      started=reading.promise;
      Object.defineProperty(request,"arrayBuffer",{value:()=>{reading.resolve();return body;}});
    }
    let response:Promise<Response>|undefined;
    handlers.get("fetch")({clientId,request,respondWith:(work:Promise<Response>)=>{response=work;}});
    if(response===undefined) throw new Error("Missing worker response");
    return {response,started};
  };
  return {send,records,renewConnection:()=>db.onversionchange?.()};
}

const bytes=(text:string)=>new TextEncoder().encode(text).buffer;
test("delayed save fixtures are valid",()=>{expect(built.success).toBe(true);expect(new Ajv().validate(schema,cases)).toBe(true);});

for(const row of cases) test(row.name,async()=>{
  const {send,records}=service();
  if (row.seed!==null) {
    expect((await send(row.firstClient,"PUT",row.seed).response).status).toBe(200);
    expect(await (await send(row.newerClient,"GET").response).text()).toBe(row.seed);
  }
  const sqlite=new Database(":memory:");
  sqlite.exec("create table document (id integer primary key, revision integer not null, data text not null)");
  if(row.seed!==null)sqlite.query("insert into document values (1,1,?)").run(row.seed);
  const own=sqlite.query("select revision from document where id=1").get() as {revision:number}|null;
  const compare=sqlite.query("update document set data=?1, revision=revision+1 where id=1 and revision=?2 returning revision");
  const create=sqlite.query("insert into document values (1,1,?) on conflict do nothing returning revision");
  const apply=(text:string)=>own?compare.get(text,own.revision):create.get(text);
  try{
    const late=Promise.withResolvers<ArrayBuffer>();
    const old=send(row.firstClient,"PUT",late.promise);
    await old.started;
    const fresh=await send(row.newerClient,"PUT",row.newer).response;
    expect(fresh.status).toBe(apply(row.newer)?200:409);
    if(row.refreshAfterNewer)expect(await (await send(row.firstClient,"GET").response).text()).toBe(row.newer);
    late.resolve(bytes(row.delayed));
    const refused=await old.response;
    const expected=[fresh.status,apply(row.delayed)?200:409];
    expect(expected).toEqual(row.expectedStatuses);
    expect([fresh.status,refused.status]).toEqual(expected);
    expect(await refused.json()).toEqual({code:"document.changed"});
    const final=await (await send(row.firstClient,"GET").response).text();
    const reference=sqlite.query("select data,revision from document where id=1").get() as {data:string;revision:number};
    expect(final).toBe(row.expected);
    expect(final).toBe(reference.data);
    expect([...records.values()].map(({version})=>version)).toEqual([reference.revision]);
  }finally{sqlite.close();}
});

test("a save admitted on a closed database cannot resume on its successor",async()=>{
  const {send,renewConnection}=service();
  expect((await send("tab-a","PUT","saved").response).status).toBe(200);
  const bytesReady=Promise.withResolvers<ArrayBuffer>();
  const stale=send("tab-a","PUT",bytesReady.promise);
  await stale.started;
  renewConnection();
  expect(await (await send("tab-a","GET").response).text()).toBe("saved");
  bytesReady.resolve(bytes("obsolete"));
  const rejected=await stale.response;
  expect(rejected.status).toBe(503);
  expect(await rejected.json()).toEqual({code:"storage.unavailable"});
  expect(await (await send("tab-a","GET").response).text()).toBe("saved");
  expect((await send("tab-a","PUT","current").response).status).toBe(200);
  expect(await (await send("tab-a","GET").response).text()).toBe("current");
});
