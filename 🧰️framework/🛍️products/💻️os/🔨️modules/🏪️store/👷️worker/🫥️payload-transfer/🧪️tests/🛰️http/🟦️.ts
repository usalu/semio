/** 🛰️ The transfer against a real HTTP server with the shape of the hub's pair-blob route: `PUT`, `GET` and `HEAD` of
 * `/spaces/{space}/blobs/{hash}`, a role per bearer token, the address checked against the bytes and the link lost mid-upload. */
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { blake3 } from "@noble/hashes/blake3.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { referencePayloads } from "../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import { hubPayloadStore, PayloadStoreRefusal, restoreReferencedBatch, uploadPayloads, type PayloadControl, type PayloadStore } from "../../🟦️.ts";

const content = (length: number, seed: number) => Uint8Array.from({ length }, (_, index) => (index * 31 + 7 + seed) % 251);
const edit: ExactWireMutationEnvelope[] = Array.from({ length: 56 }, (_, index) => ({
  mutation_id: `edit#${index}`,
  document_id: "document",
  actor: "actor",
  dependencies: [],
  observed: null,
  target: [],
  diff: { schema: "law.scene", payload: content(200_000, index) },
  inverse: { schema: "law.scene", payload: new Uint8Array(0) },
  timestamp: { actor: 1n, physical_ms: 1n, logical: 0n },
  transaction: null,
  verb: null,
  line: null,
}));
const sent = referencePayloads(edit, 11_300_000);

const blobs = new Map<string, Uint8Array>();
const puts: string[] = [];
let losses = 0;
let server: Server;
let base = "";

beforeAll(async () => {
  server = createServer((request, response) => {
    const route = /^\/spaces\/space\/blobs\/([0-9a-f]{64})$/.exec(request.url ?? "");
    const role = request.headers.authorization?.replace("Bearer ", "");
    const end = (status: number, body?: Uint8Array): void => {
      response.writeHead(status, body ? { "content-length": body.byteLength } : {});
      response.end(body);
    };
    if (!route) return end(404);
    if (role !== "editor" && role !== "viewer") return end(401);
    const hash = route[1]!;
    if (request.method !== "PUT") {
      const held = blobs.get(hash);
      return held ? end(200, request.method === "GET" ? held : undefined) : end(404);
    }
    if (role !== "editor") return end(403);
    puts.push(hash);
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => {
      if (losses > 0) {
        losses -= 1;
        request.socket.destroy();
        return;
      }
      chunks.push(chunk);
    });
    request.on("end", () => {
      const body = new Uint8Array(Buffer.concat(chunks));
      if (body.byteLength > 1_048_576) return end(413);
      if (bytesToHex(blake3(body)) !== hash) return end(400);
      blobs.set(hash, body);
      end(200);
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
});

afterAll(() => new Promise<void>((resolve) => server.close(() => resolve())));

const storeAs = (role: string): PayloadStore =>
  hubPayloadStore("space", (path, init) => fetch(base + path, { ...init, headers: { ...(init.headers as Record<string, string> | undefined), authorization: `Bearer ${role}` } }));

const control = (current: () => boolean = () => true): PayloadControl => ({ current, paused: () => false, progress: () => {}, pause: async () => {} });

describe("referenced payloads over HTTP", () => {
  test("a viewer is refused for good and stores nothing", async () => {
    await expect(uploadPayloads(storeAs("viewer"), sent.blobs, control())).rejects.toMatchObject({ status: 403 });
    await expect(uploadPayloads(storeAs("viewer"), sent.blobs, control())).rejects.toBeInstanceOf(PayloadStoreRefusal);
    expect(blobs.size).toBe(0);
  });

  test("a connection lost during the upload is retried and an editor's 11 MB edit reaches a viewer", async () => {
    losses = 3;
    expect(await uploadPayloads(storeAs("editor"), sent.blobs, control())).toBe(true);
    expect(losses).toBe(0);
    expect(blobs.size).toBe(56);
    expect(puts.length).toBe(59);
    expect(await restoreReferencedBatch(storeAs("viewer"), sent.envelopes, () => false, control())).toEqual(edit);
  });

  test("an unauthenticated answer is retried only while the link is the same", async () => {
    let turns = 4;
    expect(await uploadPayloads(storeAs("expired"), sent.blobs, control(() => turns-- > 0))).toBe(false);
  });

  test("bytes that are not the named ones are refused on both sides", async () => {
    const [hash] = sent.blobs.keys();
    await expect(storeAs("editor").store(hash!, content(10, 1))).rejects.toMatchObject({ status: 400 });
    blobs.set(hash!, content(200_000, 99));
    await expect(restoreReferencedBatch(storeAs("viewer"), sent.envelopes, () => false, control())).rejects.toThrow("hash");
  });
});
