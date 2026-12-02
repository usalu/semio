import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import Ajv from "ajv";
import fixture from "../🧪️tests/🧫️fixtures/📥️typed-download.json";
import schema from "../🧪️tests/🧫️fixtures/📥️typed-download.schema.json";
import { consumeTypedOperationEffects, TYPED_OPERATION_DOWNLOAD_CAPACITY, TypedOperationRouter, typedOperationRoutersByActor } from "./🟦️.ts";

const actor = "typed-download-fixture";
function page(generation = fixture.generation, operation = fixture.operation, filename = fixture.filename, lane = 9) {
  const body = Buffer.alloc(30), payload = Buffer.from(JSON.stringify([filename, fixture.mime, fixture.encoding, fixture.bytes]));
  body.writeUInt32LE(fixture.receiver, 0); body.writeBigUInt64LE(BigInt(operation), 4); body.writeBigUInt64LE(BigInt(generation), 12);
  body.writeUInt32LE(fixture.sequence, 20); body[24] = fixture.attempt; body[25] = lane; body.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(fixture.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), body, payload])) } };
}

describe("typed segmented download custody", () => {
  test("a foreign settling call retains the exact page across call close until its matching completion", async () => {
    expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
    const router = new TypedOperationRouter(() => {}), call = router.open("document-port", false), effect = page();
    typedOperationRoutersByActor.set(actor, router);
    await call.accept([effect] as never);
    expect(consumeTypedOperationEffects([effect] as never, call)).toEqual([]);
    call.close();
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation + 1))).toBeUndefined();
    expect(router.takeDownload(fixture.receiver + 1, BigInt(fixture.operation))).toBeUndefined();
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toMatchObject({ tag: "download-media-export", val: { filename: fixture.filename, mimeType: fixture.mime, data: String(fixture.operation) } });
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toBeUndefined();
    router.closeAll(); typedOperationRoutersByActor.delete(actor);
  });

  test("identical retries are idempotent and generation or metadata conflicts refuse", async () => {
    const router = new TypedOperationRouter(() => {}), call = router.open("refresh", false), effect = page();
    await call.accept([effect, effect] as never);
    await expect(call.accept([page(fixture.generation + 1)] as never)).rejects.toThrow();
    await expect(call.accept([page(fixture.generation, fixture.operation, "other.pdf")] as never)).rejects.toThrow();
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toBeDefined();
    await call.accept([effect] as never);
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toBeUndefined();
    router.closeAll();
  });

  test("the standalone reducer retains its original immediate-download behavior", () => {
    expect(consumeTypedOperationEffects([page()] as never).map(effect => effect.tag)).toEqual(["download-media-export"]);
  });

  test("fault and retirement clear custody without dropping another generation", async () => {
    const router = new TypedOperationRouter(() => {}), call = router.open("observer", false);
    await call.accept([page(), page(fixture.generation + 1, fixture.operation, fixture.filename, 11)] as never);
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toBeDefined();
    await call.accept([page(fixture.generation, fixture.operation + 1)] as never);
    await call.accept([page(fixture.generation, fixture.operation + 1, fixture.filename, 11)] as never);
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation + 1))).toBeUndefined();
    await call.accept([page(fixture.generation, fixture.operation + 2)] as never);
    router.closeAll();
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation + 2))).toBeUndefined();
  });

  test("capacity refuses a new page instead of evicting an undelivered download", async () => {
    const router = new TypedOperationRouter(() => {}), call = router.open("observer", false);
    for (let index = 0; index < TYPED_OPERATION_DOWNLOAD_CAPACITY; index += 1) await call.accept([page(fixture.generation, fixture.operation + index)] as never);
    await expect(call.accept([page(fixture.generation, fixture.operation + TYPED_OPERATION_DOWNLOAD_CAPACITY)] as never)).rejects.toThrow("custody is full");
    expect(router.takeDownload(fixture.receiver, BigInt(fixture.operation))).toBeDefined();
    await call.accept([page(fixture.generation, fixture.operation + TYPED_OPERATION_DOWNLOAD_CAPACITY)] as never);
    router.closeAll();
  });

  test("the channel adapter delivers only the matching completion and only once", async () => {
    const { adaptPluginHandle } = await import("../🔗️channel-adapter/🟦️.ts");
    const { createTurnOutcomeBroadcast } = await import("@semio-tech/framework-kernel");
    const { encodeAppFrame } = await import("@semio-tech/framework-os");
    const router = new TypedOperationRouter(() => {}), call = router.open("document-port", false), broadcast = createTurnOutcomeBroadcast<any>();
    typedOperationRoutersByActor.set(actor, router);
    await call.accept([page()] as never); call.close();
    const handle = { manifest: { id: "fixture", apps: [] }, createApp: async () => fixture.receiver, destroyApp: async () => {}, takeSegmentedDownloadChunk: async () => undefined, enqueue: () => {}, outcomes: broadcast.stream, dispose: async () => {} } as unknown as Parameters<typeof adaptPluginHandle>[1]["handle"];
    const adapted = await adaptPluginHandle("download-fixture", { handle, release: async () => {} }, () => actor);
    await adapted.createApp("app.demo");
    const seen: any[] = [], unsubscribe = adapted.subscribeOperationCompletions(fixture.receiver, completion => seen.push(completion));
    for (const [index, operation] of [fixture.operation + 1, fixture.operation, fixture.operation].entries()) {
      broadcast.push({ instanceId: fixture.receiver, frames: [encodeAppFrame({ OperationCompleted: { operation: BigInt(operation), revision: 3n, ui_scope: [], history_patch: [] } })] });
      for (let tick = 0; tick < 32 && seen.length <= index; tick += 1) await Promise.resolve();
    }
    expect(seen).toHaveLength(3);
    expect(seen.map(completion => completion.requestedEffects.length)).toEqual([0, 1, 0]);
    unsubscribe(); router.closeAll(); typedOperationRoutersByActor.delete(actor);
  });
});
