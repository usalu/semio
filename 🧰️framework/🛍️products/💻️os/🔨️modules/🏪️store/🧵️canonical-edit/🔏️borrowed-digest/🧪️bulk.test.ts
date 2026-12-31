import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./🔣️bulk.json";
import schema from "./🔣️bulk.schema.json";

test("bulk record witness matches independent JSON and SHA-256", () => {
 const validate = new Ajv2020().compile(schema);
 expect(validate(fixture)).toBe(true);
 const source = fixture.character.repeat(fixture.length);
 const json = Buffer.from(JSON.stringify(source));
 const domain = Buffer.from(fixture.domain);
 const prefix = Buffer.from(fixture.prefix);
 const length = (n: number) => { const bytes = Buffer.alloc(8); bytes.writeBigUInt64BE(BigInt(n)); return bytes; };
 const record = Buffer.concat([Buffer.from("semio.artifact.cursor.v2"), length(domain.length), domain, length(prefix.length), prefix, length(json.length), json]);
 expect(json.length).toBe(fixture.canonicalBytes);
 expect([...createHash("sha256").update(record).digest()]).toEqual(fixture.digest);
});
