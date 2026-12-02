/** ⏳️ Laws of the document-load gate over the language-neutral `🔣️.json` fixture: which inputs a load drops, defers or passes, and that
 * deferred inputs replay in arrival order exactly once the last load settles, never earlier and never past their capacity. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import { dispatchAfterDocumentLoadV1, createDocumentLoadGateV1, passiveCameraLoadCancellationV1, documentLoadRefusalDetailV1, documentLoadRunningV1, documentLoadWaitPolicyV1, noteDocumentLoadEndV1 } from "../../🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts";
import { createOperationDocumentLoadsV1, operationDocumentCancellationTargetV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";
import { applyLoadDocumentEffect } from "../../🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";

describe("document load wait policy", () => {
  for (const row of fixture.policy) test(`${row.action} (${row.kind ?? "undeclared"}) ${row.expect}`, () => {
    expect(documentLoadWaitPolicyV1(row.action, row.kind ?? undefined, fixture.ephemeralNoteActionId)).toBe(row.expect as "pass" | "drop" | "defer");
  });
});

describe("document load gate", () => {
  test("is idle without a load and settles at once", async () => {
    const gate = createDocumentLoadGateV1();
    expect(gate.loading("sourcing", 1)).toBe(false);
    expect(await gate.settled("sourcing", 1)).toBe("settled");
  });

  test("replays deferred inputs in arrival order after the last overlapping load releases", async () => {
    const gate = createDocumentLoadGateV1();
    const first = gate.begin("sourcing", 1);
    const second = gate.begin("sourcing", 1);
    const order: string[] = [];
    const parked = ["a", "b", "c"].map((name) => gate.settled("sourcing", 1).then(() => order.push(name)));
    expect(gate.deferred("sourcing", 1)).toBe(3);
    first();
    first();
    await Promise.resolve();
    expect(order).toEqual([]);
    expect(gate.loading("sourcing", 1)).toBe(true);
    second();
    await Promise.all(parked);
    expect(order).toEqual(["a", "b", "c"]);
    expect(gate.loading("sourcing", 1)).toBe(false);
    expect(gate.deferred("sourcing", 1)).toBe(0);
  });

  test("keeps instances and plugins apart", async () => {
    const gate = createDocumentLoadGateV1();
    const release = gate.begin("sourcing", 1);
    expect(gate.loading("sourcing", 2)).toBe(false);
    expect(gate.loading("puzzle", 1)).toBe(false);
    expect(await gate.settled("sourcing", 2)).toBe("settled");
    release();
  });

  test("answers queue-full past its capacity without parking", async () => {
    const gate = createDocumentLoadGateV1(fixture.capacity);
    const release = gate.begin("sourcing", 1);
    const parked = [gate.settled("sourcing", 1), gate.settled("sourcing", 1)];
    expect(await gate.settled("sourcing", 1)).toBe("queue-full");
    expect(gate.deferred("sourcing", 1)).toBe(fixture.capacity);
    release();
    expect(await Promise.all(parked)).toEqual(["settled", "settled"]);
  });

  test("a cancelled deferred input leaves the queue and the others still replay", async () => {
    const gate = createDocumentLoadGateV1();
    const release = gate.begin("sourcing", 1);
    const abort = new AbortController();
    const cancelled = gate.settled("sourcing", 1, abort.signal).then(() => "settled", (reason) => reason);
    const kept = gate.settled("sourcing", 1);
    abort.abort("cancelled");
    expect(await cancelled).toBe("cancelled");
    expect(gate.deferred("sourcing", 1)).toBe(1);
    release();
    expect(await kept).toBe("settled");
  });

  test("a load that begins again after settling parks new inputs again", async () => {
    const gate = createDocumentLoadGateV1();
    gate.begin("sourcing", 1)();
    const release = gate.begin("sourcing", 1);
    let replayed = false;
    const parked = gate.settled("sourcing", 1).then(() => { replayed = true; });
    await Promise.resolve();
    expect(replayed).toBe(false);
    release();
    await parked;
    expect(replayed).toBe(true);
  });
});

describe("document load end", () => {
  for (const row of fixture.loadEnds) test(`${row.cancelled === null ? "a loaded document" : row.cancelled ? "a cancelled load" : "a failed load"} ${row.refusal === null ? "leaves its action applied" : `refuses its action as ${row.refusal}`}`, () => {
    const owner: { documentLoad?: "cancelled" | "failed" } = {};
    if (row.cancelled !== null) noteDocumentLoadEndV1(owner, row.cancelled);
    expect(owner.documentLoad ?? null).toBe(row.documentLoad as "cancelled" | "failed" | null);
    expect(documentLoadRefusalDetailV1(owner) ?? null).toBe(row.refusal);
  });
});

describe("document load cancel", () => {
  test("a cancelled load reads as stopping until its last release, and only while one runs", () => {
    const gate = createDocumentLoadGateV1();
    gate.markCancelling("sourcing", 1);
    expect(gate.cancelling("sourcing", 1)).toBe(false);
    const release = gate.begin("sourcing", 1);
    expect(gate.cancelling("sourcing", 1)).toBe(false);
    gate.markCancelling("sourcing", 1);
    expect(gate.cancelling("sourcing", 1)).toBe(true);
    expect(gate.cancelling("sourcing", 2)).toBe(false);
    release();
    expect(gate.cancelling("sourcing", 1)).toBe(false);
  });

  test("only a pending or running status shows the loading band", () => {
    expect(["pending", "running", "ready", "cancelled", "fault"].map(documentLoadRunningV1)).toEqual([true, true, false, false, false]);
  });
});

describe("typed operation document loads", () => {
  const operation = { instanceId: 7, operation: 0xffff_ffff_ffff_fffen, generation: 4n };

  test("reads only the canonical cancellation authorities and preserves the full operation id", () => {
    const action = { controllerId: "sourcing-curation", action: "cancelTypedOperation" };
    const args = { operationId: "fffffffffffffffe", generation: "0000000000000004" };
    expect(operationDocumentCancellationTargetV1({ ...action, args: { ...args, windowId: "pool" } }, 7)).toEqual(operation);
    expect(operationDocumentCancellationTargetV1({ ...action, args: { ...args, extra: true } }, 7)).toBeUndefined();
    expect(operationDocumentCancellationTargetV1({ ...action, args: { ...args, operationId: "FFFFFFFFFFFFFFFE" } }, 7)).toBeUndefined();
    expect(operationDocumentCancellationTargetV1({ ...action, args: { ...args, generation: "4" } }, 7)).toBeUndefined();
  });

  for (const row of fixture.operationLoads) test(`a cancellation racing an archive load sees its real ${row.cancelResult} outcome`, async () => {
    const loads = createOperationDocumentLoadsV1();
    const active = loads.begin("sourcing", operation, () => true)!;
    expect(await loads.cancel("different-plugin", operation)).toBeUndefined();
    expect(await loads.cancel("sourcing", operation, () => false)).toBeUndefined();
    expect(await loads.cancel("sourcing", { ...operation, instanceId: 8 })).toBeUndefined();
    expect(await loads.cancel("sourcing", { ...operation, generation: 5n })).toBeUndefined();
    expect(active.signal.aborted).toBe(false);
    const cancellation = loads.cancel("sourcing", operation);
    expect(active.signal.aborted).toBe(true);
    active.finish(row.commits);
    expect(await cancellation).toBe(row.cancelResult);
    expect((await loads.cancel("sourcing", operation)) ?? null).toBe(row.laterResult);
  });

  test("cancellation during handoff reaches only the matching archive when it arrives", async () => {
    const loads = createOperationDocumentLoadsV1();
    let current = true;
    expect(await loads.cancel("sourcing", operation, () => current)).toBeUndefined();
    const other = loads.begin("sourcing", { ...operation, generation: 5n }, () => true)!;
    const handoff = loads.begin("sourcing", operation, () => current)!;
    expect(other.signal.aborted).toBe(false);
    expect(handoff.signal.aborted).toBe(true);
    handoff.finish(false);
    other.finish(true);
    expect(await loads.cancel("sourcing", operation)).toBeUndefined();
    const retired = { ...operation, instanceId: 8 };
    expect(await loads.cancel("sourcing", retired, () => current)).toBeUndefined();
    current = false;
    const replacement = loads.begin("sourcing", retired, () => true)!;
    expect(replacement.signal.aborted).toBe(false);
    replacement.finish(false);
  });

  test("the archive effect records its real commit before refreshing history", async () => {
    const operationDocumentLoads = createOperationDocumentLoadsV1();
    const archive = Promise.withResolvers<boolean>();
    const refreshing = Promise.withResolvers<void>();
    const history = Promise.withResolvers<void>();
    const transfer = new AbortController();
    const baseSession = { pluginId: "sourcing", instanceId: operation.instanceId, app: { id: "curation", label: "Curation" } };
    const loading = applyLoadDocumentEffect({
      baseSession,
      operation,
      effect: { loadDocument: { pack: [1], spr: [2] } },
      effectOwner: {},
      loadedPlugins: [{ handle: { pluginId: "sourcing", loadAppDocumentArchive: () => undefined } }],
      uiLocaleRef: { current: "en" },
      uiTerminologyRef: { current: "native" },
      historyStore: { update: () => undefined },
      loadDocumentPair: () => archive.promise,
      isCurrentEffectOwner: () => true,
      refreshHistorySnapshot: () => { refreshing.resolve(); return history.promise; },
      core: {
        operationDocumentLoads,
        documentLoadGateRef: { current: createDocumentLoadGateV1() },
        exampleBeforePickByProgramRef: { current: new Map() },
        documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: transfer.signal, progress: () => undefined, finish: () => undefined }) } },
      },
    } as unknown as Parameters<typeof applyLoadDocumentEffect>[0]);
    const cancellation = operationDocumentLoads.cancel("sourcing", operation);
    archive.resolve(true);
    await refreshing.promise;
    expect(await cancellation).toBe("committed");
    expect(await operationDocumentLoads.cancel("sourcing", operation)).toBe("committed");
    history.resolve();
    expect(await loading).toBe(true);
  });

  test("a failed, retired or expired load never has a committed witness", async () => {
    const loads = createOperationDocumentLoadsV1(fixture.capacity, fixture.capacity);
    let current = true;
    const active = loads.begin("sourcing", operation, () => current)!;
    expect(loads.begin("sourcing", operation, () => true)).toBeUndefined();
    active.finish(true);
    expect(await loads.cancel("sourcing", operation)).toBe("committed");
    current = false;
    expect(await loads.cancel("sourcing", operation)).toBeUndefined();
    const second = { ...operation, generation: 5n };
    const third = { ...operation, generation: 6n };
    const fourth = { ...operation, generation: 7n };
    const pending = loads.begin("sourcing", second, () => true)!;
    const parallel = loads.begin("sourcing", third, () => true)!;
    expect(loads.begin("sourcing", fourth, () => true)).toBeUndefined();
    pending.finish(false);
    parallel.finish(true);
    loads.begin("sourcing", fourth, () => true)!.finish(true);
    const newest = { ...operation, generation: 8n };
    loads.begin("sourcing", newest, () => true)!.finish(true);
    expect(await loads.cancel("sourcing", second)).toBeUndefined();
    expect(await loads.cancel("sourcing", third)).toBeUndefined();
    expect(await loads.cancel("sourcing", fourth)).toBe("committed");
    expect(await loads.cancel("sourcing", newest)).toBe("committed");
  });
});


test("scheduled document work waits for its own load and retries only a refused pre-dispatch", async () => {
  for (const row of fixture.scheduled) {
    const gate = createDocumentLoadGateV1(), release = gate.begin("procedural", 9);
    let calls = 0, current = true;
    const loading = new Error("document.loading"), fatal = new Error("unrelated");
    const task = dispatchAfterDocumentLoadV1(gate, "procedural", 9, () => current, async () => {
      calls++;
      if (row.case === "refusal" && calls === 1) throw loading;
      if (row.case === "fatal") throw fatal;
    }, error => error === loading);
    expect(calls).toBe(0);
    current = row.live;
    release();
    if (row.case === "fatal") await expect(task).rejects.toBe(fatal);
    else await task;
    expect(calls).toBe(row.attempts);
  }
});

for (const row of fixture.passiveFrameCancellation) test(`passive cancellation correlation: ${row.name}`, () => {
  const gate = createDocumentLoadGateV1();
  const release = gate.begin("draw", 1);
  const current = gate.captureActive("draw", row.transition === "different" ? 2 : 1);
  if (row.transition === "settled") release();
  if (row.transition === "cancelled") gate.markCancelling("draw", 1);
  const overlap = row.transition === "overlap" || row.transition === "overlap-ended" ? gate.begin("draw", 1) : undefined;
  if (row.transition === "overlap-ended") overlap?.();
  const replacement = row.transition === "replaced" ? (release(), gate.begin("draw", 1)) : undefined;
  expect(passiveCameraLoadCancellationV1(row.origin, row.verb, row.kind, row.fault, current)).toBe(row.debug);
  replacement?.(); overlap?.(); release();
});

test("the passive correlation fixture has an independently validated schema", () => {
  const validate = new Ajv().compile({ type: "object", required: ["name", "origin", "verb", "kind", "fault", "transition", "debug"], additionalProperties: false, properties: { name: { type: "string" }, origin: { enum: ["tick", "gesture", "user"] }, verb: { type: "string" }, kind: { enum: ["view", "mutation"] }, fault: { type: "string" }, transition: { enum: ["none", "settled", "cancelled", "overlap", "different", "replaced", "overlap-ended"] }, debug: { type: "boolean" } }, if: { properties: { origin: { const: "tick" }, verb: { const: "setCamera" }, kind: { const: "view" }, fault: { const: "interactive-job.cancelled" }, transition: { const: "none" } } }, then: { properties: { debug: { const: true } } }, else: { properties: { debug: { const: false } } } });
  for (const row of fixture.passiveFrameCancellation) {
    expect(validate(row), row.name).toBe(true);
    expect(validate({ ...row, debug: !row.debug }), row.name).toBe(false);
  }
});
