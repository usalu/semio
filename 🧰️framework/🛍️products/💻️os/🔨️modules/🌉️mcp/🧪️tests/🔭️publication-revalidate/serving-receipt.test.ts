import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import rows from "./serving-receipt.json" with {type:"json"};
import policy from "../../📡️stdio/🚪️gateway/🧬️schema/🔣️.json" with {type:"json"};
import {createMcpTemporaryOwnerV1} from "../../📦️binary/🧹️temporary/🟦️.ts";
import {mcpServingPublicationLineV1} from "../../🟦️.ts";
test("serving telemetry requires the exact live verified child claim",async()=>{const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const dir=mkdtempSync(join(base,"receipt-")),db=new Database(":memory:");try{const binary=join(dir,"mcp"),bytes=Buffer.from("real executable fixture"),digest=createHash("sha256").update(bytes).digest("hex");writeFileSync(binary,bytes);chmodSync(binary,0o700);const owner=createMcpTemporaryOwnerV1(dir),verified=await owner.snapshotVerified(binary,{version:1,name:"mcp",digest,bytes:bytes.length,permissions:0o700},new AbortController().signal),unverified=owner.snapshot(binary),good=owner.begin(verified),plain=owner.begin(unverified),retired=owner.begin(verified);owner.settled(retired);const validate=new Ajv({strict:true}).compile(policy.definitions.ServingPublicationRecord);for(const row of rows){const token=row.claim==="verified"?good:row.claim==="unverified"?plain:row.claim==="settled"?retired:{};const line=mcpServingPublicationLineV1(owner,token);expect(Boolean(line),row.id).toBe(row.emits);expect(db.query("select ?1=\"verified\" as emits").get(row.claim)).toEqual({emits:Number(row.emits)});if(line){expect(line.startsWith(policy.definitions.ServingPublication.const.prefix)).toBe(true);const record=JSON.parse(line.slice(policy.definitions.ServingPublication.const.prefix.length));expect(validate(record)).toBe(true);expect(record).toEqual({version:1,digest,bytes:bytes.length});}}owner.settled(good);owner.settled(plain);owner.discard();}finally{db.close();rmSync(dir,{recursive:true,force:true});}});

test("serving receipt identifies the verified catalog of an issued checkout", () => {
  const digest = "a".repeat(64), sourceDigest = "b".repeat(64), catalogRoot = resolve("fixture", "catalog");
  const owner = { claimReceipt: () => ({ version: 1 as const, digest, bytes: 42 }) };
  const expected = { version: 1, digest, bytes: 42, catalog: { sourceDigest, catalogRoot } };
  const line = mcpServingPublicationLineV1(owner, {}, expected.catalog);
  expect(line).toBe(policy.definitions.ServingPublication.const.prefix + JSON.stringify(expected));
  const validate = new Ajv({ strict: true }).compile(policy.definitions.ServingPublicationRecord);
  expect(validate(expected)).toBe(true);
  for (const bad of [{ sourceDigest: "unsealed", catalogRoot }, { sourceDigest, catalogRoot: "relative/catalog" }]) {
    expect(mcpServingPublicationLineV1(owner, {}, bad)).toBeUndefined();
  }
});
