/** 🧪️ Browser/native folder wire parity against the shared Rust corpus. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { decodeFolderArchiveLoadReplyV1, DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1, encodeFolderArchiveLoadRequestV1, folderArchiveLoadOperationV1, isFolderArchiveLoadReplyBytes, type FolderArchiveLoadRequestV1 } from "../../📥️folder-load/🟦️.ts";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📬️folder-load-wire/🔣️.json", import.meta.url), "utf8"));
const operations = JSON.parse(readFileSync(new URL("../🧫️fixtures/📬️folder-load-wire/🔢️operation.json", import.meta.url), "utf8"));
const bytes = (value: string): Uint8Array => new Uint8Array(Buffer.from(value, "hex"));
const request = (row: any): FolderArchiveLoadRequestV1 => ({ key: { ...row.key, activation: BigInt(row.key.activation), lifetime: BigInt(row.key.lifetime), sequence: BigInt(row.key.sequence) }, action: (row.action === "begin" || row.action === "begin-copy") ? { kind: row.action, seal: { bytes: row.extent ?? 6, sha256: bytes(row.sha256 ?? "00".repeat(32)) }, document: row.document ?? "d", schema: row.schema ?? "s" } : row.action === "page" ? { kind: "page", offset: row.offset, bytes: row.bytes ? bytes(row.bytes) : new Uint8Array(row.length) } : { kind: row.action } });

test("matches shared Rust request and receipt vectors", () => {
  expect(DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES_V1).toBe(4096);
  for (const row of operations) expect(folderArchiveLoadOperationV1({ instance: 1, activation: 0n, lifetime: 0n, sequence: BigInt(row.sequence) })).toBe(row.operation === null ? null : BigInt(row.operation));
  for (const row of law.requests) expect(encodeFolderArchiveLoadRequestV1(request(row))).toEqual(bytes(row.wireHex));
  for (const row of law.replies) {
    const wire = bytes(row.wireHex), reply = decodeFolderArchiveLoadReplyV1(request(row), wire);
    expect(isFolderArchiveLoadReplyBytes(wire)).toBe(true);
    expect(reply?.kind).toBe(row.reply);
    if (reply?.kind === "admitted") expect(reply).toEqual({ kind: "admitted", activation: BigInt(row.activation), lifetime: BigInt(row.lifetime) });
    if (reply?.kind === "received") expect(reply.through).toBe(row.through);
  }
});

test("rejects malformed or foreign receipts and invalid request bounds", () => {
  const row = law.replies.find((value: any) => value.reply === "received"), input = request(row), wire = bytes(row.wireHex);
  for (const invalid of [wire.subarray(0, wire.length - 1), Uint8Array.from([...wire, 0]), Uint8Array.from(wire, (byte, index) => index === 8 ? byte + 1 : byte), Uint8Array.from(wire, (byte, index) => index === 36 ? 3 : byte), Uint8Array.from(wire, (byte, index) => index === 38 ? 0 : byte)]) expect(decodeFolderArchiveLoadReplyV1(input, invalid)).toBeNull();
  expect(isFolderArchiveLoadReplyBytes(new Uint8Array([83, 69, 77]))).toBe(false);
  expect(() => encodeFolderArchiveLoadRequestV1({ ...input, action: { kind: "page", offset: 0, bytes: new Uint8Array(4097) } })).toThrow();
  const begin = request(law.requests[0]);
  if (begin.action.kind !== "begin") throw Error("fixture is not begin");
  const action = begin.action;
  for (const document of ["", "a\n", "\ud800", "a".repeat(513)]) expect(() => encodeFolderArchiveLoadRequestV1({ ...begin, action: { ...action, document } })).toThrow();
});

test("copy begin requires a fresh key and the exact action receipt", () => {
  const begin = request(law.requests.find((row: any) => row.action === "begin-copy"));
  const receipt = bytes(law.replies.find((row: any) => row.action === "begin-copy").wireHex);
  expect(decodeFolderArchiveLoadReplyV1(begin, receipt)?.kind).toBe("admitted");
  const wrong = Uint8Array.from(receipt); wrong[36] = 1;
  expect(decodeFolderArchiveLoadReplyV1(begin, wrong)).toBeNull();
  expect(() => encodeFolderArchiveLoadRequestV1({ ...begin, key: { ...begin.key, activation: 1n } })).toThrow();
  if (begin.action.kind !== "begin-copy") throw Error("fixture is not copy");
  expect(() => encodeFolderArchiveLoadRequestV1({ ...begin, action: { ...begin.action, document: "" } })).toThrow();
});

test("request keys match the shared native lifetime corpus",()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📬️folder-load-wire/🗝️key.json",import.meta.url),"utf8"));
 const schema=JSON.parse(readFileSync(new URL("../🧫️fixtures/📬️folder-load-wire/🗝️key.schema.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 for(const row of rows){const key={instance:Number(row.instance),activation:BigInt(row.activation),lifetime:BigInt(row.lifetime),sequence:BigInt(row.sequence)},action=row.action==="begin"||row.action==="begin-copy"?{kind:row.action,seal:{bytes:6,sha256:new Uint8Array(32)},document:"d",schema:"s"}:row.action==="page"?{kind:"page",offset:0,bytes:Uint8Array.of(1)}:{kind:row.action};const run=()=>encodeFolderArchiveLoadRequestV1({key,action} as FolderArchiveLoadRequestV1);if(row.valid)expect(run().length).toBeGreaterThanOrEqual(37);else expect(run).toThrow();}
});
