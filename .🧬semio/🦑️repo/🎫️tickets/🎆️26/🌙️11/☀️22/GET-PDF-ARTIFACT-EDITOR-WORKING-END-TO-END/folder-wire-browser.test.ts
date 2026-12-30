import { test, expect } from "bun:test";
import { encodeFolderRequest, decodeFolderReply, transferFolderArchive } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🟦️.ts";
import law from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json";
const bytes = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], x => parseInt(x, 16));
const key = (v: any) => ({ instance: v.instance, activation: BigInt(v.activation), lifetime: BigInt(v.lifetime), sequence: BigInt(v.sequence) });
test("folder wire matches the shared Rust vectors", () => {
  for (const row of law.requests) {
    const r: any = row;
    const action = r.action === "begin" ? { kind: "begin", extent: r.extent, sha256: bytes(r.sha256), document: r.document, schema: r.schema } : r.action === "page" ? { kind: "page", offset: r.offset, bytes: bytes(r.bytes) } : { kind: r.action };
    expect(encodeFolderRequest(key(r.key), action)).toEqual(bytes(r.wireHex));
  }
  for (const r of law.replies) {
    const action: any = r.action === "page" ? { kind: "page", offset: r.offset, bytes: new Uint8Array(r.length) } : { kind: r.action };
    const reply = decodeFolderReply(key(r.key), action, bytes(r.wireHex));
    expect(reply.kind).toBe(r.reply);
    if (r.reply === "admitted") expect(reply).toEqual({ kind: "admitted", activation: BigInt(r.activation!), lifetime: BigInt(r.lifetime!) });
    if (r.reply === "received") expect(reply).toEqual({ kind: "received", through: r.through });
  }
});

test("folder wire refuses changed identity, impossible progress and oversized pages", () => {
  const row: any = law.replies.find(row => row.reply === "received")!;
  const action: any = { kind: "page", offset: row.offset, bytes: new Uint8Array(row.length) };
  expect(() => decodeFolderReply({ ...key(row.key), instance: 8 }, action, bytes(row.wireHex))).toThrow();
  expect(() => decodeFolderReply(key(row.key), { ...action, offset: row.offset + 3 }, bytes(row.wireHex))).toThrow();
  expect(() => decodeFolderReply(key(row.key), action, bytes(row.wireHex).subarray(0, 40))).toThrow();
  expect(() => encodeFolderRequest(key(row.key), { kind: "page", offset: 0, bytes: new Uint8Array(4097) })).toThrow();
});

test("folder transfer advances acknowledged bytes and publishes only after verification and unchanged check", async () => {
  const actions: number[] = [], progress: number[] = [];
  let unchanged = false;
  const operation = await transferFolderArchive({ instance: 7, sequence: 1n, document: "doc", schema: "stdio.pdf.1.7", archive: new Uint8Array(5000), current: () => true, unchanged: async () => { unchanged = true; }, progress: done => progress.push(done), exchange: async request => {
    const tag = request[36]!; actions.push(tag);
    const size = tag === 1 ? 54 : tag === 2 ? 42 : 38;
    const reply = new Uint8Array(size); reply.set(request.subarray(0, 37)); reply[7] = 79;
    const view = new DataView(reply.buffer);
    if (tag === 1) { reply[37] = 1; view.setBigUint64(38, 3n, true); view.setBigUint64(46, 5n, true); }
    else if (tag === 2) { reply[37] = 2; view.setUint32(38, new DataView(request.buffer, request.byteOffset).getUint32(37, true) + request.length - 41, true); }
    else { if (tag === 4) expect(unchanged).toBe(true); reply[37] = tag === 3 ? 3 : 4; }
    return reply;
  } });
  expect(operation).toBe((1n << 62n) | 1n);
  expect(actions).toEqual([1, 2, 2, 3, 4]);
  expect(progress).toEqual([4096, 5000]);
});

test("folder transfer cancels its admitted lease when the stored revision changes", async () => {
  const actions: number[] = [];
  await expect(transferFolderArchive({ instance: 7, sequence: 2n, document: "doc", schema: "s", archive: new Uint8Array(6), current: () => true, unchanged: async () => { throw new Error("changed"); }, progress: () => {}, exchange: async request => {
    const tag = request[36]!; actions.push(tag);
    const reply = new Uint8Array(tag === 1 ? 54 : tag === 2 ? 42 : 38); reply.set(request.subarray(0, 37)); reply[7] = 79;
    const view = new DataView(reply.buffer);
    if (tag === 1) { reply[37] = 1; view.setBigUint64(38, 3n, true); view.setBigUint64(46, 5n, true); }
    else if (tag === 2) { reply[37] = 2; view.setUint32(38, 6, true); }
    else reply[37] = tag === 3 ? 3 : 5;
    return reply;
  } })).rejects.toThrow("changed");
  expect(actions).toEqual([1, 2, 3, 5]);
});

test("folder publish retains custody across cancellation until submission", async () => {
  const actions: number[] = []; let current = true, publishes = 0;
  const operation = await transferFolderArchive({ instance: 7, sequence: 3n, document: "doc", schema: "s", archive: new Uint8Array(6), current: () => current, unchanged: async () => {}, progress: () => {}, exchange: async request => {
    const tag = request[36]!; actions.push(tag);
    const reply = new Uint8Array(tag === 1 ? 54 : tag === 2 ? 42 : 38); reply.set(request.subarray(0, 37)); reply[7] = 79;
    const view = new DataView(reply.buffer);
    if (tag === 1) { reply[37] = 1; view.setBigUint64(38, 3n, true); view.setBigUint64(46, 5n, true); }
    else if (tag === 2) { reply[37] = 2; view.setUint32(38, 6, true); }
    else if (tag === 3) reply[37] = 3;
    else { current = false; reply[37] = publishes++ === 0 ? 0 : 4; }
    return reply;
  } });
  expect(operation).toBe((1n << 62n) | 3n);
  expect(actions).toEqual([1, 2, 3, 4, 4]);
});

test("folder transfer reports unresolved custody when cancel cannot settle", async () => {
  await expect(transferFolderArchive({ instance: 7, sequence: 4n, document: "doc", schema: "s", archive: new Uint8Array(6), current: () => true, unchanged: async () => { throw new Error("changed"); }, progress: () => {}, exchange: async request => {
    const tag = request[36]!;
    if (tag === 5) throw new Error("disconnected");
    const reply = new Uint8Array(tag === 1 ? 54 : tag === 2 ? 42 : 38); reply.set(request.subarray(0, 37)); reply[7] = 79;
    const view = new DataView(reply.buffer);
    if (tag === 1) { reply[37] = 1; view.setBigUint64(38, 3n, true); view.setBigUint64(46, 5n, true); }
    else if (tag === 2) { reply[37] = 2; view.setUint32(38, 6, true); }
    else reply[37] = 3;
    return reply;
  } })).rejects.toThrow("folder-archive.custody-unresolved");
});
