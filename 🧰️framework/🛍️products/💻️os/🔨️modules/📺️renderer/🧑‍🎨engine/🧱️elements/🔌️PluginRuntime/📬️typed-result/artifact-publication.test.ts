import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import fixture from "./artifact-publication.json";
import { createTurnOutcomeBroadcast } from "@semio-tech/framework";
import { encodeAppFrame } from "@semio-tech/framework/app-channel";
import { adaptPluginHandle } from "../🔗️channel-adapter/🟦️.ts";
import type { PluginOperationCompletion } from "../🧷️handle-contract/🟦️.ts";
import { TypedOperationRouter, typedOperationRoutersByActor } from "./🟦️.ts";

const wire = (lane: number, payload: string, operation = fixture.operation, generation = fixture.after, sequence = fixture.sequence) => {
  const header = Buffer.alloc(30), bytes = Buffer.from(payload);
  header.writeUInt32LE(fixture.receiver, 0);
  header.writeBigUInt64LE(BigInt(operation), 4);
  header.writeBigUInt64LE(BigInt(generation), 12);
  header.writeUInt32LE(sequence, 20);
  header[24] = 1;
  header[25] = lane;
  header.writeUInt32LE(bytes.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: fixture.receiver }, payload: Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, bytes]) } };
};

test("a native operation completion can consume only its own valid artifact receipt", async () => {
  const router = new TypedOperationRouter(() => {}, () => {}, () => false);
  const call = router.open("Draw canvas");
  const receipt = `{"generationBefore":${fixture.before},"generationAfter":${fixture.after}}`;
  const take = (receiver = fixture.receiver, operation = fixture.operation) => router.takeArtifactPublication(receiver, BigInt(operation));
  try {
    await call.accept([
      wire(fixture.configLane, receipt),
      wire(fixture.artifactLane, receipt + "\n"),
      wire(fixture.artifactLane, receipt, fixture.operation, fixture.before),
    ]);
    expect(take()).toBe(false);
    await call.accept([wire(fixture.artifactLane, receipt)]);
    expect(take(fixture.receiver + 1)).toBe(false);
    expect(take(fixture.receiver, "18")).toBe(false);
    expect(take()).toBe(true);
    expect(take()).toBe(false);
    await call.accept([wire(fixture.artifactLane, receipt)]);
    await call.accept([wire(fixture.faultLane, '{"code":"interactive-job.cancelled","message":"Cancelled"}', fixture.operation, fixture.after, fixture.sequence + 1)]);
    expect(take()).toBe(false);
  } finally { router.closeAll(); }
});

test("the ordinary adapter publishes artifact evidence on its exact native completion", async () => {
  const actor = "ordinary-draw-artifact-fixture";
  const outcomes = createTurnOutcomeBroadcast();
  const router = new TypedOperationRouter();
  typedOperationRoutersByActor.set(actor, router);
  const scope = {
    handle: { manifest: {}, createApp: async () => fixture.receiver, outcomes: outcomes.stream },
    release: async () => {},
  } as unknown as Parameters<typeof adaptPluginHandle>[1];
  const adapter = await adaptPluginHandle("draw", scope, () => actor);
  const instanceId = await adapter.createApp("editor");
  const delivered: PluginOperationCompletion[] = [];
  const ready = Promise.withResolvers<void>();
  const stop = adapter.subscribeOperationCompletions(instanceId, completion => {
    delivered.push(completion);
    if (delivered.length === 2) ready.resolve();
  });
  const call = router.open("Draw canvas");
  try {
    const receipt = `{"generationBefore":${fixture.before},"generationAfter":${fixture.after}}`;
    await call.accept([wire(fixture.artifactLane, receipt)]);
    const operation = BigInt(fixture.operation);
    for (const id of [operation + 1n, operation]) {
      outcomes.push({ instanceId, frames: [encodeAppFrame({ OperationCompleted: {
        operation: id, revision: 1n, ui_scope: [], history_patch: [],
      } })] });
    }
    await ready.promise;
    expect(delivered.map(completion => [completion.operation, completion.artifactPublished])).toEqual([[operation + 1n, undefined], [operation, true]]);
    expect(router.takeArtifactPublication(instanceId, operation)).toBe(false);
  } finally {
    stop();
    router.closeAll();
    typedOperationRoutersByActor.delete(actor);
    await adapter.dispose();
  }
});
