import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
import { encodeAppFrame } from "@semio-tech/framework/app-channel";
import { encodePackValue } from "@semio-tech/framework/packs";

const [runtime] = process.argv.slice(2);
const load = (name: string) => import(pathToFileURL(join(runtime!, name)).href);
const { createStartedOperationObserverV1 } = await load("📥️invocation-frames/started-operation.ts");
const { originalMediaRequest } = await load("🚚️handle-turn-drive/original-media-wire.ts");
const { pickOriginalMedia } = await load("🚚️handle-turn-drive/original-media-pick.ts");
const cases = JSON.parse(await readFile(new URL("./held-media-loan-join-cases.json", import.meta.url), "utf8"));

const started = { operationId: "9007199254740993", generation: "42" };
const sequence = 27;
const instance = 17;
const commandFrame = (seq: number) => ({
  tag: "send-message",
  val: { target: { tag: "shell", val: instance }, payload: Array.from(encodeAppFrame({ Invocation: {
    in_reply_to: seq, output: Array.from(encodePackValue(started)), diagnostics: [], ui_scope: [], history_patch: [], messages: [], mutations: [], inverse_group: [],
  } })) },
});
const token = (receiver: number, operation: bigint, generation: bigint) => [receiver, operation, generation].join(":");
const hex = (decimal: string) => BigInt(decimal).toString(16).padStart(16, "0");

for (const [label, operation, generation, receiver, retired, cloned, expected] of cases) {
  const hint = Object.freeze({ order: 53 });
  const held = { file: "first", retired };
  const hints = new WeakMap([[hint, held]]);
  const published = new Map<string, typeof held>();
  const received = cloned ? { ...hint } : hint;
  const observe = createStartedOperationObserverV1(instance, sequence, ({ operationId, generation }: typeof started) => {
    const reservation = hints.get(received);
    if (reservation !== undefined) published.set(token(instance, BigInt(operationId), BigInt(generation)), reservation);
  }, () => true);
  observe([commandFrame(sequence + 1)]);
  assert.equal(published.size, 0, label);
  observe([commandFrame(sequence)]);
  const loan = {
    operationId: hex(operation), generation: hex(generation), instanceId: receiver,
    documentId: "pdf-test-document", baseRevision: "9".repeat(64),
  };
  const parsed = originalMediaRequest({ loan, kind: 7, maximumFileBytes: 512 }, receiver);
  const owning = published.get(token(parsed.loan.instanceId, BigInt("0x" + parsed.loan.operationId), BigInt("0x" + parsed.loan.generation)));
  const selected = owning?.retired ? "cancel" : owning?.file ?? "chooser";
  assert.equal(selected, expected, label);
  if (selected === "cancel") {
    const crossings: unknown[] = [];
    let chooser = 0;
    const result = await pickOriginalMedia(parsed, {
      current: () => true,
      cross: async (frame: unknown) => { crossings.push(frame); },
    }, async () => { chooser++; return []; }, () => false, () => { throw Error("Transfer should not open"); });
    assert.equal(result, "cancelled");
    assert.equal(chooser, 0);
    assert.deepEqual(crossings, [{ kind: "cancel", loan: parsed.loan }]);
  }
}
console.log(cases.length + " held-media cases passed through mounted start and loan decoders");
