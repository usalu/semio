/** 🧪️ The shared command-size vectors: a document archive up to its ceiling is admitted, every other command stays at the answer budget. */
import { expect, test } from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🗃️archive.schema.json";
import { ACTOR_BYTE_PAGE_BYTES } from "../../../📃️page/🟦️.ts";
import { createShardCommandIngressPages, shardCommandMaximumPages } from "../../📜️wire/🟦️.ts";
import vectors from "./🗃️archive.json";

test("🗃️ whatever may be saved can be sent for loading", () => {
  expect(new Ajv2020().compile(schema)(vectors)).toBe(true);
  using db=new Database(":memory:");const oracle=db.query("select ?2 <= case when ?1 in (32,43,52,53) then 134283264 else 8388608 end as admitted");
  for (const { kind, bytes, admitted } of vectors.rows) {expect(Boolean((oracle.get(kind,bytes) as {admitted:number}).admitted)).toBe(admitted);expect([kind, bytes, Math.ceil(bytes / ACTOR_BYTE_PAGE_BYTES) <= shardCommandMaximumPages(kind)]).toEqual([kind, bytes, admitted]);}
});

test("copy and inspection preserve original bytes over the ordinary command limit",()=>{
 for(const kind of [52,53]){const command=new Uint8Array(8_388_609);command[0]=kind;command[4095]=91;command[command.length-1]=137;
  const pages=createShardCommandIngressPages({owner:5n,generation:9n,commandIndex:0,commandCount:1,instance:13,seq:21n,command});
  expect(pages).toHaveLength(2049);expect(pages[0]!.cursor.kind).toBe(kind);expect(pages[0]!.bytes[4095]).toBe(91);expect(pages.at(-1)!.bytes[0]).toBe(137);
 }
 const normal=new Uint8Array(8_388_609);normal[0]=1;expect(()=>createShardCommandIngressPages({owner:5n,generation:9n,commandIndex:0,commandCount:1,instance:13,seq:21n,command:normal})).toThrow();
});
