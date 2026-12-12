import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {verifyServedWasmStreamV1} from "./bim-served-wasm.mjs";

test("served wasm is bounded by its receipt and hashes exact bytes",async()=>{
 const base=new URL("./",import.meta.url),rows=JSON.parse(await readFile(new URL("bim-served-wasm.vectors.json",base),"utf8")),schema=JSON.parse(await readFile(new URL("bim-served-wasm.schema.json",base),"utf8"));expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:");
 try{for(const row of rows){async function* stream(){for(const chunk of row.chunks)yield Buffer.from(chunk);}let ok=true;try{await verifyServedWasmStreamV1(stream(),row);}catch{ok=false;}expect(ok,row.name).toBe(row.ok);const length=db.query("select sum(length(value)) from json_each(?1)").values(JSON.stringify(row.chunks))[0][0]??0;if(row.ok)expect(length).toBe(row.bytes);}}finally{db.close();}
 let reads=0;async function* overflow(){reads++;yield Buffer.from("oversized");reads++;yield Buffer.from("unreachable");}
 await expect(verifyServedWasmStreamV1(overflow(),{bytes:1,sha256:"a".repeat(64)})).rejects.toThrow();expect(reads).toBe(1);
 for(const bytes of [-1,1.1,Number.MAX_SAFE_INTEGER+1,NaN])await expect(verifyServedWasmStreamV1(overflow(),{bytes,sha256:"a".repeat(64)})).rejects.toThrow();
});

test("web response streams are cancelled immediately on excess bytes",async()=>{
 let cancelled=false;const body=new ReadableStream({pull(controller){controller.enqueue(new Uint8Array([1,2,3]));},cancel(){cancelled=true;}});
 await expect(verifyServedWasmStreamV1(new Response(body).body,{bytes:1,sha256:"a".repeat(64)})).rejects.toThrow("exceeds");
 expect(cancelled).toBe(true);
});
