import { strict as assert } from "node:assert";
import { it } from "vitest";
import { commandIngressBusyV1, commandIngressQueuedV1, SERIALIZE_PER_ACTOR_MAILBOX_CAPACITY, serializeCommandIngressForActor } from "../🟦️.ts";
import fixture from "./queued-cancel.json" with { type: "json" };
import { createNaturalSourceRuntimeV1 } from "../../📚️natural-source/🚪️runtime/🟦️.ts";

it("removes a canceled queued command while preserving the ordered neighbors", async () => {
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const first = serializeCommandIngressForActor(fixture.actor, async () => { started.resolve(); await finish.promise; });
  await started.promise;
  const controller = new AbortController(), reason = new DOMException("canceled while queued", "AbortError");
  const performed: string[] = [];
  const queued = fixture.queued.map(({id, order}) =>
    serializeCommandIngressForActor(fixture.actor, async () => { performed.push(id); }, "UserVisible", order, id === fixture.cancel ? controller.signal : undefined));
  const canceled = queued[fixture.queued.findIndex(command => command.id === fixture.cancel)]!;
  const outcome = canceled.then(() => "ran", error => error);
  controller.abort(reason);
  try {
    assert.equal(await Promise.race([outcome, new Promise(resolve => setTimeout(() => resolve("waiting"), 50))]), reason);
    assert.deepEqual(performed, []);
    assert.equal(commandIngressQueuedV1(fixture.actor), fixture.survivors.length);
    assert.equal(commandIngressBusyV1(fixture.actor), true);
  } finally { finish.resolve(); await first; await Promise.allSettled(queued); }
  assert.deepEqual(performed, fixture.survivors);
  assert.equal(commandIngressBusyV1(fixture.actor), false);
});

it("keeps an active command under its own cancellation and publication handling", async () => {
  const actor = fixture.actor + "-active";
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<number>(), controller = new AbortController();
  const active = serializeCommandIngressForActor(actor, async () => { started.resolve(); return finish.promise; }, "UserVisible", undefined, controller.signal);
  await started.promise;
  controller.abort();
  assert.equal(commandIngressBusyV1(actor), true);
  finish.resolve(41);
  assert.equal(await active, 41);
  assert.equal(commandIngressBusyV1(actor), false);
});


it("settles an evicted queued command without waiting for its abort signal", async () => {
  const actor = fixture.actor + "-evicted", started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const first = serializeCommandIngressForActor(actor, async () => { started.resolve(); await finish.promise; });
  await started.promise;
  const controller = new AbortController();
  const evicted = serializeCommandIngressForActor(actor, async () => assert.fail("evicted command ran"), "Background", undefined, controller.signal);
  const outcome = evicted.then(() => "ran", error => error);
  const survivors = Array.from({length: SERIALIZE_PER_ACTOR_MAILBOX_CAPACITY}, () =>
    serializeCommandIngressForActor(actor, async () => 1, "Interactive"));
  try {
    assert.match(String(await Promise.race([outcome, new Promise(resolve => setTimeout(() => resolve("waiting"), 50))])), /queue evicted/u);
    assert.equal(controller.signal.aborted, false);
  } finally { finish.resolve(); await first; await Promise.all(survivors); }
});


it("retires a fresh file instance while an unrelated command still holds the lane", async () => {
  const actor = fixture.actor + "-file";
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const first = serializeCommandIngressForActor(actor, async () => { started.resolve(); await finish.promise; });
  await started.promise;
  const controller = new AbortController(), reason = new DOMException("canceled while waiting for file admission", "AbortError");
  const retired: number[] = [];
  const runtime = createNaturalSourceRuntimeV1({
    openInstance: async () => 41,
    destroyInstance: async id => { retired.push(id); },
    holdLane: (_id, _run, signal) => serializeCommandIngressForActor(actor, async () => assert.fail("canceled file started"), "UserVisible", undefined, signal),
    yieldTurn: async () => {},
    now: () => 0,
  });
  const result = runtime.openNaturalSource("app", {formatKind:"s.stdio.idf@25.2",extension:".idf",mediaType:"text/plain",binary:true}, new Blob(["Version,25.2;"]), {
    signal: controller.signal, progress: () => {},
  }).then(() => "ran", error => error);
  await Promise.resolve();
  controller.abort(reason);
  try {
    assert.equal(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("waiting"), 50))]), reason);
    assert.deepEqual(retired, [41]);
    assert.equal(commandIngressBusyV1(actor), true);
  } finally { finish.resolve(); await first; await result; }
});
