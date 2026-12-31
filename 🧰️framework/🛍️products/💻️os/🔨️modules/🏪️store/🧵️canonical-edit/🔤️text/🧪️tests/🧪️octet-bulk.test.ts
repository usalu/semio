import { expect,test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { createHash } from "node:crypto";
import fixture from "./🧫️octet-bulk.json";
import schema from "./🧫️octet-bulk.schema.json";
test("octet base64 vectors match independent Node encoding",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 for(const row of fixture.rows){const bytes=Buffer.from(Array.from({length:row.length},(_,i)=>(i*73+19)%256));const json=Buffer.from(JSON.stringify({payload:bytes.toString("base64")}));expect(json.toString()).toBe(row.json);const domain=Buffer.from("edit-forward"),prefix=Buffer.alloc(32),len=(n:number)=>{const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt(n));return b};const wire=Buffer.concat([Buffer.from("semio.artifact.cursor.v2"),len(domain.length),domain,len(prefix.length),prefix,len(json.length),json]);expect([...createHash("sha256").update(wire).digest()]).toEqual(row.digest);}
});
