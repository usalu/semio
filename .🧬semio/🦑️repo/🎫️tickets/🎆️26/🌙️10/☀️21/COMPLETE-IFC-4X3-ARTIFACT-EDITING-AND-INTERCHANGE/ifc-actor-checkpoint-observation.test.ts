import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🪢️canonical-checkpoint-pair-v1.json";
import schema from "./ifc-actor-checkpoint-observation.schema.json";
import { actorCheckpointWitnessProposalV1, observeActorCheckpointV1 } from "./ifc-actor-checkpoint-observation";

const item = fixture.pairs.find(row => row.id === "checked-in-multi-record")!;
const { spaceId, documentId, ...selected } = item.selection;
const selection = { ...selected, aggregateSha256: item.aggregateSha256 };
const frontier = selection.baselineFrontier;
const binding = { scope: { spaceId, documentId }, selection, acknowledged: { document_id: frontier.documentId, head_edit_ordinal: frontier.headEditOrdinal, head_edit_id: frontier.headEditId, last_commit_seq: frontier.lastCommitSeq, chain_hash: frontier.chainHash } };
const context = (signal = new AbortController().signal) => ({ spaceId, documentId, locale: "en", signal, a: {}, b: {} }) as never;
function owner(actor: "a" | "b" = "a") {
  let live = true;
  return {
    actor,
    retire: () => { live = false; },
    async capture() { return { binding, assertCurrent() { if (!live) throw Error("retired actor"); } }; },
    async readPair() { return new Response(Buffer.from(item.bodyHex, "hex"), { headers: { "content-type": fixture.mediaType } }); },
  };
}

test("both bounded actor observations compose with the real witness interface", async () => {
  const value = await actorCheckpointWitnessProposalV1(owner(), owner("b")).observe("initial", context());
  expect(new Ajv().validate(schema, value.a)).toBe(true);
  expect(value.a).toEqual(value.b);
  expect(Object.keys(value.a as object).sort()).toEqual(["aggregateSha256", "checkpointId", "descriptorDigestV1", "documentId", "head", "spaceId"]);
});

test("wrong actor scope and retired owner cannot return evidence", async () => {
  const a = owner(), bad = { ...binding, scope: { ...binding.scope, spaceId: "foreign" } };
  await expect(observeActorCheckpointV1(context(), "a", { ...a, async capture() { return { binding: bad, assertCurrent() {} }; } })).rejects.toThrow("scope");
  const b = owner("b");
  await expect(observeActorCheckpointV1(context(), "b", { ...b, async readPair() { b.retire(); return new Response(Buffer.from(item.bodyHex, "hex"), { headers: { "content-type": fixture.mediaType } }); } })).rejects.toThrow("retired actor");
});

test("cancellation prevents a scoped actor result", async () => {
  const controller = new AbortController(), a = owner();
  controller.abort(Error("cancelled"));
  await expect(observeActorCheckpointV1(context(controller.signal), "a", a)).rejects.toThrow("cancelled");
});

test("cancellation stops a capture that never returns", async () => {
  const controller = new AbortController(), entered = Promise.withResolvers<void>();
  const a = owner();
  const pending = observeActorCheckpointV1(context(controller.signal), "a", {
    ...a, async capture() { entered.resolve(); return new Promise<never>(() => {}); },
  });
  await entered.promise;
  controller.abort(Error("capture cancelled"));
  expect(await Promise.race([pending.catch(error => String(error)), Bun.sleep(200).then(() => "timeout")])).toContain("capture cancelled");
});

test("retirement during body read cannot publish evidence", async () => {
  const a = owner(), started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const stream = new ReadableStream<Uint8Array>({
    async pull(controller) { started.resolve(); await finish.promise; controller.enqueue(Buffer.from(item.bodyHex, "hex")); controller.close(); },
  }, { highWaterMark: 0 });
  const pending = observeActorCheckpointV1(context(), "a", {
    ...a, async readPair() { return new Response(stream, { headers: { "content-type": fixture.mediaType } }); },
  });
  await started.promise;
  a.retire();
  finish.resolve();
  await expect(pending).rejects.toThrow("retired actor");
});

test("failure of one actor cancels the other actor's pending capture", async () => {
  const started = Promise.withResolvers<void>(), stopped = Promise.withResolvers<void>();
  const a = owner(), b = owner("b");
  const first = { ...a, async capture() { await started.promise; throw Error("actor failed"); } };
  const second = { ...b, async capture(signal: AbortSignal) {
    started.resolve();
    await new Promise<void>(resolve => signal.addEventListener("abort", () => { stopped.resolve(); resolve(); }, { once: true }));
    throw Error("cancelled");
  } };
  await expect(actorCheckpointWitnessProposalV1(first, second).observe("initial", context())).rejects.toThrow("actor failed");
  expect(await Promise.race([stopped.promise.then(() => true), Bun.sleep(200).then(() => false)])).toBe(true);
});
