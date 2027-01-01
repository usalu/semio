import { afterAll, describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { SemioFaultError, type FaultNoticeDefinition } from "@semio-tech/framework";
import { syncShellLabelLocale } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { dispatchFaultNoticeV1, settledFaultNoticeV1 } from "../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import fixture from "../🧪️tests/🧫️fixtures/🔔️typed-operation-fault-notices.json";
import { commandIngressFaultError, consumeTypedOperationEffects, quietOperationFaultsV1, operationFaultIsQuietV1, operationFaultIsSettlingV1, operationFaultFanouts, operationFaultSettlers, operationTerminalFanouts, publishOperationFault, isTypedOperationFault, TYPED_OPERATION_UNDECODABLE_FAULT, TypedOperationRouter, typedOperationFaultError, withTypedOperationCall } from "./🟦️.ts";
import { OperationDiagnosticObservers } from "@semio-tech/framework/actor/wire-turn/diagnostic/delivery";
import Ajv2020 from "ajv";
import { diagnosticControlledSchema as faultSchema } from "@semio-tech/framework-diagnostic-ts/testing/fixtures";
import { valueRefusalSchema as valueSchema } from "@semio-tech/framework/value/testing/fixtures";
import { createInstanceTable, type PluginHandleScope } from "../🪢️handle-scope/🟦️.ts";
import { createUnsolicitedHostEffectsV1 } from "../🏁️operation-completion/🟦️.ts";

const app = { faultNotices: fixture.table as unknown as readonly FaultNoticeDefinition[] };
const token = (sequence: number) => ({ receiver: fixture.receiver, operation: BigInt(fixture.operation), generation: BigInt(fixture.generation), sequence, attempt: 1 });

function page(lane: number, text: string, sequence: number) {
  const body = Buffer.alloc(30);
  body.writeUInt32LE(fixture.receiver, 0);
  body.writeBigUInt64LE(BigInt(fixture.operation), 4);
  body.writeBigUInt64LE(BigInt(fixture.generation), 12);
  body.writeUInt32LE(sequence, 20);
  body[24] = 1;
  body[25] = lane;
  const payload = Buffer.from(text);
  body.writeUInt32LE(payload.length, 26);
  return { tag: "send-message", val: { target: { tag: "shell", val: String(fixture.receiver) }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), body, payload])) } };
}

function surfaced(error: SemioFaultError, locale: "en" | "de") {
  syncShellLabelLocale(locale);
  return settledFaultNoticeV1(error.fault, app, fixture.terminology);
}

describe("typed-operation fault pages become SemioFaultErrors the shell tells in the person's language", () => {
  afterAll(() => syncShellLabelLocale("en"));

  for (const row of fixture.cases) {
    test(`${row.id}: the consumed page throws a SemioFaultError whose notice reads in en and de`, () => {
      const call = new TypedOperationRouter(() => {}, () => {}, () => false).open("fixture");
      let thrown: unknown;
      try { consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(row.page), 0)] as never, call); } catch (error) { thrown = error; }
      expect(thrown).toBeInstanceOf(SemioFaultError);
      const error = thrown as SemioFaultError;
      expect(error.fault.code).toBe(row.page.code);
      expect(error.fault.params).toEqual((row.page as { params?: Record<string, string> }).params);
      for (const locale of ["en", "de"] as const) expect<unknown>(surfaced(error, locale)).toEqual(row.expected[locale]);
    });
  }

  test("a payload that is not a Fault object is still a SemioFaultError naming the code, never a plain Error", () => {
    const error = typedOperationFaultError(fixture.undecodable.text);
    expect(error).toBeInstanceOf(SemioFaultError);
    expect(error.fault.code).toBe(TYPED_OPERATION_UNDECODABLE_FAULT);
    expect(error.fault.code).toBe(fixture.undecodable.code);
    expect(error.message).toBe(fixture.undecodable.text);
    for (const locale of ["en", "de"] as const) expect<unknown>(surfaced(error, locale)).toEqual(fixture.undecodable.expected[locale]);
  });

  test("a fault page parked for its own call rejects that call with the decoded SemioFaultError", async () => {
    const row = fixture.cases[0]!;
    const actorId = `fault-notice#${fixture.receiver}`;
    await expect(withTypedOperationCall(actorId, "owner", async (owner) => {
      await withTypedOperationCall(actorId, "observer", async (observer) => {
        owner.observe(token(0));
        expect(observer.fault(token(3), JSON.stringify(row.page))).toBe(false);
      });
    })).rejects.toMatchObject({ name: "SemioFaultError", fault: { code: row.page.code } });
  });

  test("a settled fault no awaiting call owns reaches the instance's subscribers, localized, exactly once", () => {
    const row = fixture.cases[0]!;
    const received: SemioFaultError[] = [];
    const listeners = new OperationDiagnosticObservers<SemioFaultError>(4, () => {});
    operationFaultFanouts.set(fixture.receiver, listeners);
    try {
      listeners.subscribe((error) => received.push(error));
      const router = new TypedOperationRouter(() => {}, () => {}, publishOperationFault);
      expect(router.fault(router.open("drain"), token(3), JSON.stringify(row.page))).toBe(false);
      expect(received.length).toBe(1);
      for (const locale of ["en", "de"] as const) expect<unknown>(surfaced(received[0]!, locale)).toEqual(row.expected[locale]);
    } finally {
      operationFaultFanouts.delete(fixture.receiver);
    }
  });

  for (const row of fixture.cases) {
    test(`${row.id}: a window refresh that first observes an action's fault page neither adopts nor throws it, and the instance's notice reads in en and de`, async () => {
      const published: SemioFaultError[] = [];
      const reported: string[] = [];
      const router = new TypedOperationRouter((code) => reported.push(code), () => {}, (_receiver, error) => { published.push(error); return true; });
      const refresh = router.open("refresh-ui", false);
      expect(consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(row.page), 0)] as never, refresh).map((effect) => effect.tag)).toEqual([]);
      expect(published.length).toBe(1);
      expect(reported).toEqual([]);
      for (const locale of ["en", "de"] as const) expect<unknown>(surfaced(published[0]!, locale)).toEqual(row.expected[locale]);
      const actorId = `fault-notice-refresh#${fixture.receiver}`;
      await expect(withTypedOperationCall(actorId, "refresh-ui", async (call) => call.observe(token(0)), false)).resolves.toBe(false);
    });
  }

  test("the refusal of an operation the host started itself is logged and not told, once", () => {
    const published: SemioFaultError[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, (_receiver, error) => { published.push(error); return true; }, () => false);
    const refused = () => consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(fixture.cases[0]!.page), 0)] as never, router.open("refresh-ui", false));
    quietOperationFaultsV1(fixture.receiver, BigInt(fixture.operation));
    refused();
    expect(published).toEqual([]);
    refused();
    expect(published.length).toBe(1);
  });

  test("a completion listener observes quiet status without consuming fault fan-out", () => {
    const published: SemioFaultError[] = [];const quiet: boolean[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, (_receiver, error) => { published.push(error); return true; }, (receiver, operation) => { quiet.push(operationFaultIsQuietV1(receiver, operation)); return true; });
    const refused = () => consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(fixture.cases[0]!.page), 0)] as never, router.open("refresh-ui", false));
    quietOperationFaultsV1(fixture.receiver, BigInt(fixture.operation));refused();refused();
    expect(quiet).toEqual([true, false]);expect(published).toHaveLength(1);expect(operationFaultIsQuietV1(fixture.receiver, BigInt(fixture.operation))).toBe(false);
  });

  test("a non-presenting completion listener does not consume fault fan-out", () => {
    const received: string[] = [];const observed: boolean[] = [];
    operationFaultSettlers.set(fixture.receiver, new Set([(operation: bigint) => { observed.push(operationFaultIsSettlingV1(fixture.receiver, operation)); }]));
    try {const router=new TypedOperationRouter(() => {}, () => {}, (_receiver, error) => { received.push(error.fault.code); return true; });consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(fixture.cases[0]!.page), 0)] as never,router.open("refresh-ui",false));expect(observed).toEqual([true]);expect(received).toEqual([fixture.cases[0]!.page.code]);expect(operationFaultIsSettlingV1(fixture.receiver, BigInt(fixture.operation))).toBe(false);} finally {operationFaultSettlers.delete(fixture.receiver);}
  });

  test("archive commands deliver a foreign action fault to its subscriber and retain their own reply", async () => {
    const { encodeAppCommand } = await import("@semio-tech/framework/app-channel");
    const { inspectEncodedAppCommand } = await import("../📥️invocation-frames/🟦️.ts");
    const fault = fixture.cases[0]!.page;
    for (const command of fixture.archiveObservers) {
      const wire = Object.fromEntries(Object.entries(command).map(([name, value]) => [
        name, "operation" in value ? { ...value, operation: BigInt(value.operation) } : value,
      ]));
      const inspected = inspectEncodedAppCommand([encodeAppCommand(wire as Parameters<typeof encodeAppCommand>[0])]);
      const received: string[] = [];
      const router = new TypedOperationRouter(() => {}, () => {}, (_instance, error) => { received.push(error.fault.code); return true; });
      const call = router.open(inspected.operation, inspected.adoptsTypedOperation);
      expect(consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(fault), 0)] as never, call)).toEqual([]);
      expect(received).toEqual([fault.code]);
      call.close();
    }
  });

  test("a fault page whose owning call already returned also settles the waiter of its operation, so the input that started it never stays pending", () => {
    const row = fixture.cases[0]!;
    const settled: { readonly receiver: number; readonly operation: bigint; readonly code: string }[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, (receiver, operation, error) => { settled.push({ receiver, operation, code: error.fault.code }); return true; });
    expect(consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(row.page), 0)] as never, router.open("drain", false))).toEqual([]);
    expect(settled).toEqual([{ receiver: fixture.receiver, operation: BigInt(fixture.operation), code: row.page.code }]);
  });

  test("a refusal page that arrives inside the call that owns its operation reaches that call tagged as a typed-operation fault, and the dispatch tells it with the settled words", () => {
    const refusal = { origin: "app", code: "fem3d.reference.node-unknown", severity: "error", message: "'ghost' is not in this document", scope: {}, retryable: false };
    const call = new TypedOperationRouter(() => {}, () => {}, () => true).open("dispatch");
    let thrown: unknown;
    try { consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(refusal), 0)] as never, call); } catch (error) { thrown = error; }
    expect(thrown).toBeInstanceOf(SemioFaultError);
    expect(isTypedOperationFault(thrown)).toBe(true);
    expect(isTypedOperationFault(new SemioFaultError({ ...refusal, origin: "app" } as never))).toBe(false);
    const undeclared = { faultNotices: [] as readonly FaultNoticeDefinition[] };
    try {
      for (const locale of ["en", "de"] as const) {
        syncShellLabelLocale(locale);
        expect(dispatchFaultNoticeV1(refusal, undeclared, "native", false), "a refusal thrown before any operation keeps the generic refusal").toBeNull();
        const told = dispatchFaultNoticeV1(refusal, undeclared, "native", true);
        expect(told?.text, locale).toContain("fem3d.reference.node-unknown");
        expect(told?.text, locale).toContain("'ghost'");
        expect(told).toEqual(settledFaultNoticeV1(refusal as never, undeclared, "native"));
      }
    } finally {
      syncShellLabelLocale("en");
    }
  });

  test("an owned stale fault does not prevent a later foreign operation from settling", () => {
    const stale = { origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false };
    const settled: bigint[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, (_receiver, operation) => { settled.push(operation); return true; });
    const call = router.open("owner");
    call.observe(token(0));
    const foreign = page(fixture.faultLane, JSON.stringify(stale), 3);
    const bytes = Buffer.from(foreign.val.payload);
    bytes.writeBigUInt64LE(BigInt(fixture.operation) + 1n, Buffer.byteLength("semio.typed-operation-page.v1\0") + 4);
    foreign.val.payload = Array.from(bytes);
    expect(() => consumeTypedOperationEffects([page(fixture.faultLane, JSON.stringify(stale), 3), foreign] as never, call)).toThrow("superseded");
    expect(settled).toEqual([BigInt(fixture.operation) + 1n]);
    call.close();
  });
  test("accepted stale faults settle their exact operations before a nested call can fail", async () => {
    const stale = JSON.stringify({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
    const settled: bigint[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, (_receiver, operation) => { settled.push(operation); return true; });
    const call = router.open("command", false);
    const first = page(fixture.faultLane, stale, 3);
    const second = page(fixture.faultLane, stale, 3);
    const bytes = Buffer.from(second.val.payload);
    bytes.writeBigUInt64LE(BigInt(fixture.operation) + 1n, Buffer.byteLength("semio.typed-operation-page.v1\0") + 4);
    second.val.payload = Array.from(bytes);
    await call.accept([first] as never);
    await call.accept([second] as never);
    expect(settled).toEqual([BigInt(fixture.operation), BigInt(fixture.operation) + 1n]);
    expect(consumeTypedOperationEffects([first, second] as never, call)).toEqual([]);
    expect(settled).toHaveLength(2);
    call.close();
  });
  test("closing a call with a parked fault settles that operation exactly once", async () => {
    const settled: [number, bigint][] = [];
    const published: string[] = [];
    const router = new TypedOperationRouter(
      () => {},
      () => {},
      (_receiver, error) => { published.push(error.fault.code); return true; },
      (receiver, operation) => { settled.push([receiver, operation]); return true; },
    );
    const call = router.open("owner");
    const observer = router.open("observer", false);
    call.observe(token(0));
    const fault = page(fixture.faultLane, JSON.stringify(fixture.cases[0]!.page), 3);
    await observer.accept([fault] as never);
    expect(settled).toEqual([]);
    call.close();
    call.close();
    observer.close();
    expect(settled).toEqual([[fixture.receiver, BigInt(fixture.operation)]]);
    expect(published).toEqual([fixture.cases[0]!.page.code]);
  });
  test("an accepted owned stale fault settles its exact waiter once and remains the call fault", async () => {
    const stale = JSON.stringify({ origin: "framework", code: "interactive-job.stale", severity: "error", message: "superseded", scope: {}, retryable: false });
    const settled: bigint[] = [];
    const notices: string[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, (_receiver, error) => { notices.push(error.fault.code); return true; }, (_receiver, operation) => { settled.push(operation); return true; });
    const call = router.open("command");
    call.observe(token(0));
    const fault = page(fixture.faultLane, stale, 3);
    await call.accept([fault] as never);
    await call.accept([fault] as never);
    expect(settled).toEqual([BigInt(fixture.operation)]);
    expect(notices).toEqual([]);
    expect(consumeTypedOperationEffects([fault] as never, call)).toEqual([]);
    expect(call.takeFault()).toBe(stale);
    expect(call.takeFault()).toBeNull();
    call.close();
  });
  for (const [name, lane, ends] of [["terminal", fixture.terminalLane, 1], ["fault", fixture.faultLane, 1], ["result", 7, 0]] as const) {
    test(`a ${name} page ${ends ? "tells" : "does not tell"} the terminal subscribers the exact token, also when a foreign call observes it`, async () => {
      const ended: unknown[] = [];
      const listeners = new OperationDiagnosticObservers<ReturnType<typeof token>>(4, () => {});
      const unsubscribe = listeners.subscribe((seen) => ended.push(seen));
      operationTerminalFanouts.set(fixture.receiver, listeners);
      try {
        const router = new TypedOperationRouter(() => {}, () => {}, () => true, () => true);
        router.open("owner").observe(token(0));
        await router.open("observer", false).accept([page(lane, JSON.stringify(fixture.cases[0]!.page), 3)] as never);
        expect(ended).toEqual(ends ? [token(3)] : []);
        unsubscribe();
        await router.open("later", false).accept([page(lane, "{}", 4)] as never);
        expect(ended).toHaveLength(ends);
      } finally { operationTerminalFanouts.delete(fixture.receiver); }
    });
  }
  test("a successful operation raises and publishes nothing", () => {
    const published: SemioFaultError[] = [];
    const call = new TypedOperationRouter(() => {}, () => {}, (_receiver, error) => { published.push(error); return true; }).open("fixture");
    const consumed = consumeTypedOperationEffects([page(fixture.terminalLane, "typed-operation-complete", 0)] as never, call);
    expect(consumed.map((effect) => effect.tag)).toEqual(["typed-operation-terminal-seen"]);
    expect(published).toEqual([]);
  });

  test("without subscribers a settled fault is logged with its code instead of dropped", () => {
    const logged: string[] = [];
    const original = console.error;
    console.error = (message: string) => { logged.push(message); };
    try {
      expect(publishOperationFault(fixture.receiver, typedOperationFaultError(JSON.stringify(fixture.cases[0]!.page)))).toBe(false);
    } finally {
      console.error = original;
    }
    expect(logged).toEqual([`${fixture.cases[0]!.page.code}: ${fixture.cases[0]!.page.message}`]);
  });

  test("every fixture fault page is admitted by the diagnostic Fault schema (Ajv, third party)", () => {
    const ajv = new Ajv2020({ strict: true }).addSchema(valueSchema).addSchema(faultSchema);
    const validate = ajv.getSchema(`${faultSchema.$id}#/$defs/Fault`)!;
    for (const row of fixture.cases) {
      const decoded = typedOperationFaultError(JSON.stringify(row.page)).fault;
      const admitted = { ...decoded, retainedProgress: { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 } };
      expect(validate(admitted), `${row.id}: ${JSON.stringify(validate.errors)}`).toBe(true);
      expect(decoded.code).toBe(row.page.code);
    }
  });

  test("releasing an instance drops its fault fan-out so no subscription outlives it", () => {
    const listeners = new OperationDiagnosticObservers<SemioFaultError>(4, () => {});
    listeners.subscribe(() => {});
    operationFaultFanouts.set(fixture.receiver, listeners);
    const scope = {
      pluginId: "fixture", state: { disposing: false }, closingInstances: new Set<number>(), actorIdByInstance: new Map(), appIdByInstance: new Map(),
      documentBindings: new Map(), documentBindingGenerations: new Map(), lifecycleByInstance: new Map(), uiOwnerByInstance: new Map(), uiRetirementByInstance: new Map(),
      uiSurfaceByInstance: new Map(), uiIntakesByInstance: new Map(), uiReadsByInstance: new Map(),
      unsolicitedHostEffects: createUnsolicitedHostEffectsV1(),
    } as unknown as PluginHandleScope;
    createInstanceTable(scope).releaseInstanceMaps(fixture.receiver, `fault-notice-release#${fixture.receiver}`);
    expect(operationFaultFanouts.has(fixture.receiver)).toBe(false);
  });
});

test("React reports an accounted terminal Poll once for its live instance", async () => {
  const { createTurnPump } = await import("../🚚️handle-turn-drive/🟦️.ts");
  for (const { terminal, replaced, notices } of fixture.terminalPoll) {
    const receiver = fixture.receiver;
    const fault = new Error("accounted Poll failure");
    const lease = { actorId: "fixture-poll", assertActive() {} };
    const owners = new Map([[receiver, lease.actorId]]);
    const faults: SemioFaultError[] = [];
    const outcomes: unknown[] = [];
    const observers = new OperationDiagnosticObservers<SemioFaultError>(4, () => {});
    observers.subscribe(error => faults.push(error));
    operationFaultFanouts.set(receiver, observers);
    let claimed = false;
    const pump = createTurnPump({
      pluginId: "fixture", actorIdByInstance: owners, closingInstances: new Set(), documentBindings: new Map(),
      state: { disposing: false }, turnOutcomes: { push: (outcome: unknown) => outcomes.push(outcome) },
      shardClient: {
        captureActorActivation: () => lease,
        takeTerminalActorFailure(error: unknown, activation: unknown) {
          if (claimed || !terminal || error !== fault || lease !== activation) return false;
          claimed = true;
          return true;
        },
      },
    } as never, {
      requireActorId: () => lease.actorId,
      submitTurn: async () => {
        if (replaced) owners.set(receiver, "replacement");
        throw fault;
      },
    } as never, {} as never, {} as never);
    try {
      await pump.drainTypedOperations(receiver);
      await pump.drainTypedOperations(receiver);
      expect(faults.map(error => ({ code: error.fault.code, message: error.fault.message }))).toEqual(
        Array.from({ length: notices }, () => ({ code: "actor.poll.failed", message: fault.message })),
      );
      expect(outcomes).toEqual([{ instanceId: receiver, error: fault }, { instanceId: receiver, error: fault }]);
    } finally { operationFaultFanouts.delete(receiver); }
  }
});

test("a command refused on its way in keeps the guest's fault, and the notice says in a sentence what to do", () => {
  syncShellLabelLocale("en");
  const error = commandIngressFaultError("bim", JSON.stringify({ origin: "app", code: "app.example.unreadable", severity: "error", message: "missing required field 'groups'" }));
  expect(isTypedOperationFault(error)).toBe(true);
  expect((error as SemioFaultError).fault.message).toContain("missing required field 'groups'");
  expect(dispatchFaultNoticeV1((error as SemioFaultError).fault, app, fixture.terminology, isTypedOperationFault(error))?.text).toBe("The program cannot use this input, so nothing was changed. Check what you entered or opened and try again.");
  expect(commandIngressFaultError("bim", "unknown fault").message).toBe("plugin bim: command ingress fault: unknown fault");
});
