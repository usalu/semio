/** 🧪️ The shared transfer scenario against a hub modelled as a map that verifies every put with `@noble/hashes`, and the
 * blob frames of the shared wire fixture. */
import { describe, expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import byteFiles from "../../../🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files/🔣️.json";
import fixture from "../../../🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🔣️.json";
import { EncodeJob, imageLink, unwrapBlob, type TileLink } from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { decodeClientFrame, decodeServerFrame, encodeClientFrame, encodeServerFrame } from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/📡️wire/🟦️.ts";
import type { WireBlobReply, WireBlobRequest } from "../../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import { BlobFetch, BlobTransferFault, BlobUpload, referenceLineLinks } from "../🟦️.ts";

type Blobs = Map<string, Uint8Array>;
const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
const address = (bytes: Uint8Array): string => hex(blake3(bytes));
const flipped = (bytes: Uint8Array): Uint8Array => bytes.map((byte, at) => (at === bytes.length - 1 ? byte ^ 1 : byte));

function image(): { root: TileLink; blobs: Blobs } {
  const { width, height } = fixture.image;
  const pixels = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) pixels.set([x & 255, y & 255, Math.floor(x / 128) + 5 * Math.floor(y / 128), 255], (y * width + x) * 4);
  const blobs: Blobs = new Map();
  const job = new EncodeJob(width, height);
  job.step(pixels, blobs, Number.MAX_SAFE_INTEGER);
  return { root: imageLink(job.result!), blobs };
}

class Hub {
  puts = 0;
  readonly held: Blobs;
  constructor(held: Blobs = new Map()) {
    this.held = held;
  }
  handle(request: WireBlobRequest, flip = false): WireBlobReply[] {
    if ("Query" in request) return [{ Missing: { request: request.Query.request, hashes: request.Query.hashes.filter((hash) => !this.held.has(hash)) } }];
    if ("Put" in request) {
      this.puts++;
      const { hash, encoding } = request.Put, stored = flip ? flipped(request.Put.bytes) : request.Put.bytes;
      try {
        const raw = unwrapBlob(encoding, stored, hash);
        if (address(raw) !== hash) throw new Error("mismatch");
        this.held.set(hash, raw);
        return [{ Ack: { hash } }];
      } catch {
        return [{ Refused: { hash, code: "sync.blob-mismatch" } }];
      }
    }
    return request.Get.hashes.map((hash) => {
      const raw = this.held.get(hash);
      return raw ? { Data: { hash, encoding: "raw" as const, bytes: raw } } : { Absent: { hash } };
    });
  }
}

async function upload(transfer: BlobUpload, hub: Hub, local: Blobs, loseAfter?: number, flip?: number): Promise<void> {
  for (;;) {
    const frames = await transfer.advance(async (hash) => local.get(hash));
    if (frames.length === 0 && !transfer.busy) {
      expect(transfer.complete).toBe(true);
      return;
    }
    for (const frame of frames) {
      const put = "Put" in frame;
      const replies = hub.handle(frame, put && flip === hub.puts + 1);
      if (put && loseAfter === hub.puts) {
        loseAfter = undefined;
        transfer.reconnect();
        break;
      }
      for (const reply of replies) transfer.receive(reply);
    }
  }
}

async function download(fetch: BlobFetch, hub: Hub, local: Blobs, loseAfter?: number, flip?: number): Promise<void> {
  let seen = 0;
  for (;;) {
    const request = await fetch.advance(async (hash) => local.get(hash));
    if (request === undefined) {
      if (fetch.busy) continue;
      expect(fetch.complete).toBe(true);
      return;
    }
    for (let reply of hub.handle(request)) {
      seen++;
      if (flip === seen && "Data" in reply) reply = { Data: { ...reply.Data, bytes: flipped(reply.Data.bytes) } };
      await fetch.receive(reply, async (hash, bytes) => void local.set(hash, bytes));
      if (loseAfter === seen) {
        loseAfter = undefined;
        fetch.reconnect();
        break;
      }
    }
  }
}

const faultCode = async (work: Promise<void>): Promise<string> => {
  try {
    await work;
  } catch (error) {
    return (error as BlobTransferFault).code;
  }
  return "no fault";
};

describe("blob transfer", () => {
  const { root, blobs } = image();

  test("the image is the fixture's tree and every address is its @noble/hashes BLAKE3", () => {
    expect(blobs.size).toBe(fixture.blobs);
    for (const [hash, bytes] of blobs) expect(address(bytes)).toBe(hash);
  });

  test("upload brings every blob to the hub once, also across a lost connection", async () => {
    for (const [loseAfter, expected] of [[undefined, fixture.upload.cold], [fixture.upload.resumed.connectionLostAfterPuts, fixture.upload.resumed]] as const) {
      const transfer = new BlobUpload(), hub = new Hub();
      transfer.add([root]);
      await upload(transfer, hub, blobs, loseAfter);
      expect(hub.held.size).toBe(blobs.size);
      for (const [hash, bytes] of hub.held) expect(address(bytes)).toBe(hash);
      expect(hub.puts).toBe(expected.puts);
      expect(transfer.status(false).completed).toBe(blobs.size);
      transfer.add([root]);
      expect(transfer.complete).toBe(true);
    }
  });

  test("a blob damaged on the way is refused and sent again", async () => {
    const transfer = new BlobUpload(), hub = new Hub();
    transfer.add([root]);
    expect(await faultCode(upload(transfer, hub, blobs, undefined, fixture.upload.corrupted.flippedPut))).toBe(fixture.upload.corrupted.code);
    for (const [hash, bytes] of hub.held) expect(address(bytes)).toBe(hash);
    transfer.reconnect();
    await upload(transfer, hub, blobs);
    expect(hub.held.size).toBe(fixture.upload.corrupted.heldAfterRetry);
  });

  test("upload sends only what the hub lacks and reports a blob this device lacks", async () => {
    const hub = new Hub(new Map([...blobs].slice(0, fixture.upload.partlyHeld.heldBefore))), transfer = new BlobUpload();
    transfer.add([root]);
    await upload(transfer, hub, blobs);
    expect(hub.puts).toBe(fixture.upload.partlyHeld.puts);
    const local = new Map(blobs);
    local.delete(root.hash);
    const again = new BlobUpload();
    again.add([root]);
    expect(await faultCode(upload(again, hub, local))).toBe(fixture.upload.missingLocally.code);
  });

  test("a replica fetches the blobs it lacks and refuses a damaged one", async () => {
    for (const [loseAfter, expected] of [[undefined, fixture.download.cold], [fixture.download.resumed.connectionLostAfterReplies, fixture.download.resumed]] as const) {
      const fetch = new BlobFetch(), local: Blobs = new Map();
      fetch.add([root]);
      await download(fetch, new Hub(new Map(blobs)), local, loseAfter);
      expect(local.size).toBe(expected.fetched);
      for (const [hash, bytes] of local) expect(address(bytes)).toBe(hash);
    }
    const fetch = new BlobFetch(), local: Blobs = new Map();
    fetch.add([root]);
    expect(await faultCode(download(fetch, new Hub(new Map(blobs)), local, undefined, fixture.download.corrupted.flippedReply))).toBe(fixture.download.corrupted.code);
    for (const [hash, bytes] of local) expect(address(bytes)).toBe(hash);
  });

  test("two clients of one hub converge on an image", async () => {
    const hub = new Hub(), author = new BlobUpload(), reader = new BlobFetch(), received: Blobs = new Map();
    author.add([root]);
    await upload(author, hub, blobs);
    reader.add([root]);
    await download(reader, hub, received);
    expect([...received.keys()].sort()).toEqual([...blobs.keys()].sort());
    for (const [hash, bytes] of received) expect([address(bytes), bytes]).toEqual([hash, blobs.get(hash)!]);
  });

  test("the blob frames are the fixture's wire bytes both ways", () => {
    for (const row of fixture.frames.client) {
      const frame = { Blob: row.blob } as never;
      const request = "Put" in row.blob ? { Blob: { Put: { ...(row.blob as { Put: { hash: string; encoding: "raw"; bytes: number[] } }).Put, bytes: Uint8Array.from((row.blob as { Put: { bytes: number[] } }).Put.bytes) } } } : frame;
      expect(hex(encodeClientFrame(request, "command"))).toBe(row.hex);
      expect(decodeClientFrame(encodeClientFrame(request, "command")).frame).toEqual(request);
    }
    for (const row of fixture.frames.server) {
      const bytes = Uint8Array.from(row.hex.match(/../g)!, (pair) => Number.parseInt(pair, 16));
      const decoded = decodeServerFrame(bytes).frame;
      expect(hex(encodeServerFrame(decoded, "command"))).toBe(row.hex);
      expect(Object.keys((decoded as { Blob: object }).Blob)).toEqual([row.kind]);
    }
  });
});

/** 🧱️ One fixture file and its byte tree, built here with `@noble/hashes` alone. */
function byteFile(row: (typeof byteFiles.files)[number]): { bytes: Uint8Array; blobs: Blobs } {
  const bytes = Uint8Array.from({ length: row.byteSize }, (_, at) => ((at + row.seed + Math.floor(at / 65_536) * 7) % 251) ^ (at % 65_536 === 0 ? Math.floor(at / 65_536 / 251) : 0));
  const blobs: Blobs = new Map(), chunks: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += 65_536) {
    const chunk = bytes.subarray(at, at + 65_536);
    chunks.push(blake3(chunk));
    blobs.set(hex(blake3(chunk)), chunk);
  }
  if (chunks.length > 1) {
    const node = new Uint8Array(chunks.length * 32);
    chunks.forEach((chunk, at) => node.set(chunk, at * 32));
    blobs.set(address(node), node);
  }
  return { bytes, blobs };
}

describe("byte files named by an edit", () => {
  for (const row of byteFiles.files) {
    test(`${row.name} reaches the hub and a second device whole, over a lost socket`, async () => {
      const { bytes, blobs: local } = byteFile(row);
      expect(local.size).toBe(row.blobs);
      expect(local.has(row.root)).toBe(true);
      const hub = new Hub(), author = new BlobUpload();
      author.add(referenceLineLinks([row.line]));
      await upload(author, hub, local, Math.min(3, row.blobs));
      expect(hub.held.size).toBe(row.blobs);
      expect(author.status(false)).toMatchObject({ completed: row.blobs, total: row.blobs });
      const reader = new BlobFetch(), received: Blobs = new Map();
      reader.add(referenceLineLinks([row.line]));
      await download(reader, hub, received, Math.min(2, row.blobs));
      expect(received.size).toBe(row.blobs);
      const [length, chunks] = [row.byteSize, row.blobs === 1 ? [row.root] : Array.from({ length: row.blobs - 1 }, (_, at) => hex(received.get(row.root)!.subarray(at * 32, at * 32 + 32)))];
      const whole = new Uint8Array(length);
      chunks.forEach((hash, at) => whole.set(received.get(hash)!, at * 65_536));
      expect(Buffer.compare(whole, bytes)).toBe(0);
    }, 120_000);
  }

  test("a damaged node is never walked", async () => {
    const row = byteFiles.files[1]!;
    const { blobs: local } = byteFile(row);
    local.set(row.root, flipped(local.get(row.root)!));
    const author = new BlobUpload();
    author.add(referenceLineLinks([row.line]));
    expect(await faultCode(upload(author, new Hub(), local))).toBe("blob.hash-mismatch");
  });
});
