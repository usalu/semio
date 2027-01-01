import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { parseBrowserActorActionRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorActionMailboxV1 } from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import { encodePackValue } from "@semio-tech/framework/packs";
import { DOCUMENT_ACTOR_RECOVERY_FRESH_V1 } from "../../../🚑️actor-recovery/🟦️.ts";
import { createHostedNaturalSourceSenderV1 } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📚️natural-source/🌐️hosted/🟦️.ts";
import { sendNaturalFilesToActionV1 } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts";
import { ReservationActionDispatch } from "../🟦️.ts";
import { ReservationPollLanes } from "../../🛤️poll-lanes/🟦️.ts";
import { ReservationSession } from "../../🗃️state/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import fractional from "./hosted-clock.json" with { type: "json" };
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json" with { type: "json" };

const owner = fixture.owner;
const MIB = 1024 * 1024;

/** 🎭️ The real dispatcher, lane and mailbox in front of a fake guest and a fake hub that keeps what the actor commits. */
function hostedDocument(options: { readonly write?: boolean; readonly refusal?: Uint8Array; readonly success?: Uint8Array; readonly onPage?: (session: ReservationSession) => void; readonly deferred?: boolean; readonly prepareError?: Error } = {}) {
  let owed: ReturnType<typeof turn> | undefined;
  const hub = { commits: [] as number[] };
  const guest = { events: [] as string[], received: 0, staged: [] as { pageIndex: number; length: number }[], decided: false };
  let waiting: { index: number; length: number }[] = [];
  let loan: unknown, seq = 0n, extent = 0;
  const turn = (phase?: string, result = "accepted", pageIndex?: number, notice?: Uint8Array) => ({
    status: { tag: "idle" },
    commandIngress: { kind: 0, ...(phase === undefined ? {} : { naturalSourceAck: { loan, owner: 0n, seq, kind: 241, extent, phase, pageIndex, result, notice } }) },
  });
  const child = {
    async invoke(path: string[], args: unknown[]) {
      if (path[1] === "stageCommandPage") {
        waiting.push({ index: (args[0] as { pageIndex: number }).pageIndex, length: (args[1] as Uint8Array).byteLength });
        return undefined;
      }
      if (waiting.length > 0) {
        const last = waiting.at(-1)!.index;
        for (const page of waiting) guest.received += page.length;
        guest.staged.push(...waiting.map((page) => ({ pageIndex: page.index, length: page.length })));
        waiting = [];
        options.onPage?.(session);
        return turn("page", "accepted", last);
      }
      const [event] = args[0] as { tag: string; val: { seq: bigint; extent: number; control?: string } }[];
      if (event?.tag === "natural-source-prepare") {
        if (options.prepareError) throw options.prepareError;
        ({ seq, extent } = event.val);
        loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0 };
        guest.events.push("prepare");
        return turn("prepare");
      }
      if (event?.tag === "natural-source-control") {
        const control = event.val.control!;
        guest.events.push(control);
        if (control !== "complete") return turn(control);
        if (options.refusal) return turn("complete", "refused", undefined, options.refusal);
        const receipt = turn("complete", "accepted", undefined, options.success);
        if (options.deferred) {
          owed = receipt;
          return turn("complete", "pending");
        }
        guest.decided = true;
        return receipt;
      }
      if (owed === undefined) return turn();
      const receipt = owed;
      owed = undefined;
      guest.decided = true;
      return receipt;
    },
  };
  const docAbort = new AbortController();
  const artifact = { docAbort, closed: true, artifactBootstrap: null, artifactRebootstrapRequired: null, requiredTailFrontier: null, actorRecovery: DOCUMENT_ACTOR_RECOVERY_FRESH_V1 };
  const lease = { fields: () => ({ grant: { write: options.write ?? true }, scope: owner.scope, surface: { surfaceId: owner.verifiedSurfaceId, windowKindId: "model", appId: "bim" }, package: { pluginId: "bim" } }), renderSurfaces: () => ({ windows: [{ key: "model" }], panels: [] }) };
  const session = new ReservationSession(artifact as never, lease as never, {} as never, () => docAbort.abort(), () => BigInt(owner.activationGeneration));
  Object.assign(session, { child, documentBinding: {}, documentBindingGeneration: 1n, documentBackboneReady: true, coldApplied: {} });
  session.renderedSurfaceRevisions.set("model", owner.surfaceRevision);
  let retired = 0;
  const wiring = {
    session, backbone: { assertDocumentOwnerCurrent() {} }, retirement: { close() { retired += 1; } }, surfaces: { async refreshDocumentSurfaces() {} },
    patches: {
      async driveTurnResult() {
        if (!guest.decided) return 0;
        guest.decided = false;
        hub.commits.push(guest.received);
        return 1;
      },
    },
  } as unknown as ConstructorParameters<typeof ReservationActionDispatch>[0];
  const lanes = new ReservationPollLanes(wiring);
  Object.assign(wiring, { lanes });
  /** 🔁️ Another turn of the actor, as a redraw or a document delivery asks for one. */
  const redraw = async () => void (await lanes.invokePoll(child as never, [], null, () => {}));
  const dispatcher = new ReservationActionDispatch(wiring);
  const validator = new Ajv({ strict: true });
  validator.addSchema(schema);
  const validRequest = validator.getSchema(schema.$id + "#/definitions/request")!;
  const validResult = validator.getSchema(schema.$id + "#/definitions/result")!;
  const invalid: unknown[] = [];
  const mailbox: BrowserActorActionMailboxV1 = new BrowserActorActionMailboxV1((request) => {
    void (async () => {
      if (!validRequest(request)) invalid.push(validRequest.errors);
      const result = await dispatcher.dispatchAction(request);
      if (!validResult(result)) invalid.push(validResult.errors);
      mailbox.settle(result);
    })().catch((error: Error) => mailbox.close(error.message));
  });
  return { hub, guest, session, mailbox, invalid, redraw, owes: () => owed !== undefined, retired: () => retired };
}

async function importFile(document: ReturnType<typeof hostedDocument>, options: { readonly size?: number; readonly abortAfterPages?: AbortController; readonly between?: () => Promise<void>; readonly clockStep?: number } = {}) {
  const notices: { notice: string; detail?: string }[] = [];
  const published: number[] = [];
  const shown: string[] = [];
  let reads = 0;
  let clock = 0;
  const size = options.size ?? 3 * MIB;
  const file = { name: "issues.bcf", size, slice: (start = 0, end = size) => ({ arrayBuffer: async () => ((reads += 1), new ArrayBuffer(end - start)) }) as Blob };
  const abort = options.abortAfterPages ?? new AbortController();
  await sendNaturalFilesToActionV1({
    spec: { accept: [".bcf"], mediaType: "application/octet-stream", maximumBytes: 8 * MIB }, actionId: "importIssues", args: encodePackValue({}), instanceId: 7, files: [file],
    word: (told) => ({ text: `${told.code} ${told.params?.name ?? ""}`.trim(), kind: "info", code: told.code }), show: (words) => shown.push(words.text),
    send: createHostedNaturalSourceSenderV1({
      cross: (step) => document.mailbox.crossNaturalSource(owner, step), publish: async (result) => void published.push(result.mutationCount), yieldTurn: async () => await options.between?.(), now: () => clock += options.clockStep ?? 1_000,
    }),
    track: () => ({ signal: abort.signal, progress: () => {}, finish: () => {} }),
    notify: (notice, _name, options) => notices.push(options?.detail === undefined ? { notice } : { notice, detail: options.detail }),
    current: () => true,
  });
  return { notices, published, shown, reads: () => reads };
}

test("a file for a server-hosted document reaches the verified actor and its mutations reach the hub", async () => {
  const document = hostedDocument();
  const outcome = await importFile(document);
  expect(outcome.notices).toEqual([]);
  expect(document.guest.events).toEqual(["prepare", "begin", "complete"]);
  expect(document.guest.staged).toHaveLength(48);
  expect(document.hub.commits).toEqual([3 * MIB]);
  expect(outcome.published).toEqual([1]);
  expect(document.invalid).toEqual([]);
  expect(document.retired()).toBe(0);
});

test("a hosted file import completes on the renderer's fractional clock", async () => {
  const document = hostedDocument();
  const outcome = await importFile(document, { size: fractional.size, clockStep: fractional.clockStep });
  expect(outcome.notices).toEqual([]);
  expect(document.guest.events).toEqual(fractional.events);
  expect(document.hub.commits).toEqual([fractional.size]);
  expect(document.invalid).toEqual([]);
});

test("hosted transfer sequences stay unique through clock ties and regression", async () => {
  const started = new Error("prepare reached"), sequences: bigint[] = [];
  const file = new Blob(["x"]), signal = new AbortController().signal;
  const declaration = { formatKind: "importIssues", extension: ".bcf", mediaType: "application/octet-stream", binary: true };
  for (const { nowMs, attempts } of fractional.sequenceSamples) {
    for (let attempt = 0; attempt < attempts; attempt++) {
      const sender = createHostedNaturalSourceSenderV1({
        cross: async step => {
          expect(step.events[0]?.kind).toBe("natural-source-prepare");
          const seq = BigInt(step.seq);
          expect(seq).toBeGreaterThan(sequences.at(-1) ?? 0n);
          sequences.push(seq);
          throw started;
        },
        publish: async () => {}, yieldTurn: async () => {}, now: () => nowMs,
      });
      await expect(sender(7, declaration, { id: "importIssues", args: new Uint8Array() }, file, { signal, progress: () => {} })).rejects.toMatchObject({ reason: "unconfirmed-retirement", cause: started });
    }
  }
  const database = new Database(":memory:");
  try {
    const order = database.query("SELECT COUNT(*) AS count, COUNT(DISTINCT value) AS distinct_count FROM json_each(?)").get(JSON.stringify(sequences.map(String)));
    expect(order).toEqual({ count: sequences.length, distinct_count: sequences.length });
    const inversions = database.query("SELECT COUNT(*) AS count FROM (SELECT CAST(value AS INTEGER) AS seq, LAG(CAST(value AS INTEGER)) OVER (ORDER BY CAST(key AS INTEGER)) AS prior FROM json_each(?)) WHERE seq <= prior").get(JSON.stringify(sequences.map(String)));
    expect(inversions).toEqual({ count: 0 });
  } finally { database.close(); }
});

test("an unauthenticated admission-looking error cannot confirm retirement", async () => {
  const original = new Error("action-read-only"), sender = createHostedNaturalSourceSenderV1({ cross: async () => { throw original; }, publish: async () => {}, yieldTurn: async () => {}, now: () => 1 });
  const declaration = { formatKind: "importIssues", extension: ".bcf", mediaType: "application/octet-stream", binary: true };
  await expect(sender(7, declaration, { id: "importIssues", args: new Uint8Array() }, new Blob(["x"]), { signal: new AbortController().signal, progress: () => {} })).rejects.toMatchObject({ reason: "unconfirmed-retirement", cause: original });
});

test("an authenticated rejection from publication does not reject the prepare crossing", async () => {
  const document = hostedDocument({ write: false });
  let offered: Parameters<typeof document.mailbox.crossNaturalSource>[1] | undefined;
  const sender = createHostedNaturalSourceSenderV1({
    cross: async step => { offered = step; return { mutationCount: 1, hostEffects: [], historyPatches: [] } as never; },
    publish: async () => await document.mailbox.crossNaturalSource(owner, offered!),
    yieldTurn: async () => {}, now: () => 1,
  });
  const declaration = { formatKind: "importIssues", extension: ".bcf", mediaType: "application/octet-stream", binary: true };
  await expect(sender(7, declaration, { id: "importIssues", args: new Uint8Array() }, new Blob(["x"]), { signal: new AbortController().signal, progress: () => {} })).rejects.toMatchObject({ reason: "unconfirmed-retirement", cause: { message: "action-read-only" } });
});

test("a wake rejection cannot settle an earlier unresolved prepare", async () => {
  const document = hostedDocument({ write: false });
  let captured: unknown;
  const sender = createHostedNaturalSourceSenderV1({
    cross: async step => {
      if (step.events[0]?.kind === "natural-source-prepare") {
        try { await document.mailbox.crossNaturalSource(owner, step); } catch (error) { captured = error; }
        return { mutationCount: 0, hostEffects: [], historyPatches: [] } as never;
      }
      throw captured;
    },
    publish: async () => {}, yieldTurn: async () => {}, now: () => 1,
  });
  const declaration = { formatKind: "importIssues", extension: ".bcf", mediaType: "application/octet-stream", binary: true };
  await expect(sender(7, declaration, { id: "importIssues", args: new Uint8Array() }, new Blob(["x"]), { signal: new AbortController().signal, progress: () => {} })).rejects.toMatchObject({ reason: "unconfirmed-retirement", cause: { message: "action-read-only" } });
});

test("a guest failure named like an admission refusal stays unconfirmed", async () => {
  for (const reason of fractional.admissionReasons) {
    const document = hostedDocument({ prepareError: new Error(reason) });
    const outcome = await importFile(document);
    expect(outcome.notices).toEqual([{ notice: "import-interrupted" }]);
    expect(outcome.reads()).toBe(0);
    expect(document.retired()).toBe(1);
  }
});

test("a notice on a taken file is shown", async () => {
  const outcome = await importFile(hostedDocument({ success: encodePackValue({ code: "bcf.imported", severity: "info", params: { name: "2" } }) as Uint8Array }));
  expect(outcome.shown).toEqual(["bcf.imported 2"]);
  expect(outcome.notices).toEqual([]);
});

test("a refusal shows the guest's words and commits nothing", async () => {
  const document = hostedDocument({ refusal: encodePackValue({ code: "bcf.no-topics", severity: "error", params: { name: "issues" } }) });
  const outcome = await importFile(document);
  expect(outcome.notices).toEqual([{ notice: "action-file-failed", detail: "bcf.no-topics issues" }]);
  expect(document.guest.events).toEqual(["prepare", "begin", "complete", "cancel"]);
  expect(document.hub.commits).toEqual([]);
  expect(document.retired()).toBe(0);
});

test("cancel releases the guest's file and commits nothing", async () => {
  const abort = new AbortController();
  const document = hostedDocument({ onPage: () => abort.abort() });
  const outcome = await importFile(document, { abortAfterPages: abort });
  expect(outcome.notices).toEqual([{ notice: "import-cancelled" }]);
  expect(document.guest.events).toEqual(["prepare", "begin", "cancel"]);
  expect(document.hub.commits).toEqual([]);
});

test("a short connection loss midway does not stop a started file", async () => {
  const document = hostedDocument({ onPage: (session) => void (session.documentBackboneReady = false) });
  const outcome = await importFile(document);
  expect(outcome.notices).toEqual([]);
  expect(document.hub.commits).toEqual([3 * MIB]);
});

test("a file is not started while the shared document is catching up", async () => {
  const document = hostedDocument();
  document.session.documentBackboneReady = false;
  const outcome = await importFile(document);
  expect(outcome.reads()).toBe(0);
  expect(outcome.notices).toEqual([{ notice: "action-file-failed" }]);
  expect(document.guest.events).toEqual([]);
});

test("a connection lost for good midway reports the interruption and commits nothing", async () => {
  const document = hostedDocument({ onPage: (session) => void (session.child = null) });
  const outcome = await importFile(document);
  expect(outcome.notices).toEqual([{ notice: "import-interrupted" }]);
  expect(document.hub.commits).toEqual([]);
  expect(document.retired()).toBe(1);
});

test("a person without write permission is told so and no byte of the file is read", async () => {
  const document = hostedDocument({ write: false });
  const outcome = await importFile(document);
  expect(outcome.notices).toEqual([{ notice: "import-read-only" }]);
  expect(outcome.reads()).toBe(0);
  expect(document.guest.events).toEqual([]);
  expect(document.hub.commits).toEqual([]);
});

test("a receipt another turn of the actor takes still reaches the driver with its next step", async () => {
  const document = hostedDocument({ deferred: true, success: encodePackValue({ code: "bcf.imported", severity: "info", params: { name: "2" } }) as Uint8Array });
  const outcome = await importFile(document, { between: async () => { if (document.owes()) await document.redraw(); } });
  expect(outcome.shown).toEqual(["bcf.imported 2"]);
  expect(outcome.notices).toEqual([]);
  expect(document.guest.events).toEqual(["prepare", "begin", "complete"]);
});

test("a cancel after the receipt went to another turn reports the file as taken", async () => {
  const abort = new AbortController();
  const document = hostedDocument({ deferred: true });
  const outcome = await importFile(document, { abortAfterPages: abort, between: async () => {
    if (!document.owes()) return;
    await document.redraw();
    abort.abort();
  } });
  expect(outcome.notices).toEqual([]);
  expect(document.guest.events).toEqual(["prepare", "begin", "complete", "cancel"]);
});

test("the actor lane carries nothing but natural source traffic for its own instance", () => {
  const request = (payload: unknown) => ({ ...owner, actionSequence: 1, kind: "browser-actor-action", payload });
  const step = (events: unknown[]) => ({ kind: "natural-source", seq: "5", events, pages: [] });
  expect(() => parseBrowserActorActionRequestV1(request(step([{ kind: "wake", payload: null }])))).not.toThrow();
  for (const events of [[], [{ kind: "ui-intent", payload: { seq: 5n, extent: 1 } }], [{ kind: "natural-source-prepare", payload: { instanceId: 7, seq: 5n, extent: 1 } }]]) {
    expect(() => parseBrowserActorActionRequestV1(request(step(events)))).toThrow();
  }
});
