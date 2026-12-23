/** 🧪️ An 11 MB edit from one replica to another through a blob store: interrupted upload, resume, a second open and wrong bytes. */
import { describe, expect, test } from "vitest";
import {
  referencePayloads,
} from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import { hubPayloadStore, PayloadStoreRefusal, restoreReferencedBatch, uploadPayloads, type PayloadControl, type PayloadProgress } from "../🟦️.ts";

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

function hub() {
  const blobs = new Map<string, Uint8Array>();
  const requests: string[] = [];
  let failing = 0;
  let status = 503;
  return {
    blobs,
    requests,
    fail(times: number, code = 503) {
      failing = times;
      status = code;
    },
    store: hubPayloadStore("space", async (path, init) => {
      const hash = path.slice("/spaces/space/blobs/".length);
      requests.push(`${init.method} ${hash}`);
      if (init.method === "PUT" && failing > 0) {
        failing -= 1;
        return { ok: false, status };
      }
      if (init.method === "PUT") blobs.set(hash, new Uint8Array(init.body as Uint8Array));
      const held = blobs.get(hash);
      return { ok: held !== undefined, status: held ? 200 : 404, arrayBuffer: async () => held!.slice().buffer };
    }),
  };
}

function control(current: () => boolean = () => true, seen: PayloadProgress[] = []): PayloadControl {
  return { current, paused: () => false, progress: (progress) => seen.push(progress), pause: async () => {} };
}

const sent = referencePayloads(edit, 11_300_000);
const nothingHeld = () => false;

describe("referenced payload transfer", () => {
  test("an interrupted upload resumes without sending a stored blob again, and two replicas read the edit back", async () => {
    const server = hub();
    let turns = 20;
    expect(await uploadPayloads(server.store, sent.blobs, control(() => turns-- > 0))).toBe(false);
    const stored = server.blobs.size;
    expect(stored).toBeGreaterThan(0);
    server.requests.length = 0;
    server.fail(2);
    const seen: PayloadProgress[] = [];
    expect(await uploadPayloads(server.store, sent.blobs, control(undefined, seen))).toBe(true);
    expect(server.requests.filter((request) => request.startsWith("PUT")).length).toBe(56 - stored + 2);
    expect(seen.some((progress) => progress.waiting)).toBe(true);
    expect(seen.at(-1)).toMatchObject({ completed: 56, total: 56, waiting: false });
    for (let open = 0; open < 2; open++) expect(await restoreReferencedBatch(server.store, sent.envelopes, nothingHeld, control())).toEqual(edit);
  });

  test("a missing blob is waited for and nothing is applied when the link goes first", async () => {
    const server = hub();
    let turns = 5;
    const seen: PayloadProgress[] = [];
    expect(await restoreReferencedBatch(server.store, sent.envelopes, nothingHeld, control(() => turns-- > 0, seen))).toBeUndefined();
    expect(seen.at(-1)).toMatchObject({ completed: 0, waiting: true });
  });

  test("wrong bytes are refused and a final answer is not retried", async () => {
    const server = hub();
    await uploadPayloads(server.store, sent.blobs, control());
    const [hash] = sent.blobs.keys();
    server.blobs.set(hash!, content(200_000, 99));
    await expect(restoreReferencedBatch(server.store, sent.envelopes, nothingHeld, control())).rejects.toThrow("hash");
    const refusing = hub();
    refusing.fail(1, 403);
    await expect(uploadPayloads(refusing.store, sent.blobs, control())).rejects.toBeInstanceOf(PayloadStoreRefusal);
  });

  test("a paused transfer asks the store nothing until it is resumed", async () => {
    const server = hub();
    let turns = 3;
    expect(await uploadPayloads(server.store, sent.blobs, { ...control(), paused: () => turns-- > 0 })).toBe(true);
    expect(turns).toBeLessThan(0);
    expect(server.requests.filter((request) => request.startsWith("PUT")).length).toBe(56);
    const stopped = hub();
    let polls = 3;
    expect(await uploadPayloads(stopped.store, sent.blobs, { ...control(() => polls-- > 0), paused: () => true })).toBe(false);
    expect(stopped.requests).toEqual([]);
  });

  test("rows this replica already holds are not fetched", async () => {
    const server = hub();
    expect(await restoreReferencedBatch(server.store, sent.envelopes, () => true, control())).toEqual(sent.envelopes);
    expect(server.requests).toEqual([]);
  });
});
