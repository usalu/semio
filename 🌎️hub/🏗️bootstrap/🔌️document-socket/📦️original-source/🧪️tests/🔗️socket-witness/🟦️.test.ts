import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {blake3} from "@noble/hashes/blake3.js";
import {blake3Hex} from "../../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts";
import cases from "./🔣️.json";
import schema from "./🧬️.json";

const framed = (...parts:string[]) => {const rows:Uint8Array[]=[];for(const part of parts){const bytes=new TextEncoder().encode(part),size=new Uint8Array(8);new DataView(size.buffer).setBigUint64(0,BigInt(bytes.length),true);rows.push(size,bytes);}return Buffer.concat(rows);};

test("socket identity binding rejects stale and cross-socket replies",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema);expect(validate(cases),JSON.stringify(validate.errors)).toBe(true);
 const digest=(session:string)=>{const bytes=framed(cases.domain,session),oracle=Buffer.from(blake3(bytes)).toString("hex");expect(blake3Hex(bytes)).toBe(oracle);return oracle;};
 for(const [index,session] of cases.sessions.entries())expect(digest(session)).toBe(cases.digests[index]);
 for(const row of cases.cases){const opened=digest(row.opened),reply=digest(row.reply),current=digest(row.current);expect(opened===reply&&reply===current,row.id).toBe(row.accepted);}
 const source=readFileSync(new URL("../../../../../../🧰️framework/🔨️modules/📡️replication/📡️wire/🦀️.rs",import.meta.url),"utf8");expect(source).toContain("canvas-original-socket/v1");
});
