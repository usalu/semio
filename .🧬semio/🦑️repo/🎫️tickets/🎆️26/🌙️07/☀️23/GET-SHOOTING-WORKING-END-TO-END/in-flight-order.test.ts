import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { Page } from "playwright";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { decodeObservation, inFlightAtLoss, installWireObserver, type RecoveryObservation } from "./recovery-wire-observer.ts";
import { shootingWorkerFailure } from "./recovery-browser-support.ts";
import fixture from "./in-flight-order.json" with { type: "json" };

test("the observer forwards the original transferable and sees its acknowledgement and Worker error", async () => {
  const outbound: { wire: Uint8Array }[] = [];
  class FixtureWorker extends EventTarget {
    postMessage(message: { wire: Uint8Array }, transfer: ArrayBuffer[]) {
      outbound.push(structuredClone(message, { transfer }));
    }
  }
  const scope = globalThis as Record<string, unknown>;
  const initialWorker = Object.getOwnPropertyDescriptor(scope, "Worker");
  const initialReport = Object.getOwnPropertyDescriptor(scope, "reportShootingRecoveryWire");
  const mainFrame = {};
  const page = {
    exposeBinding: async (name: string, callback: (source: { frame: object }, capture: unknown) => void) => {
      scope[name] = async (capture: unknown) => callback({ frame: mainFrame }, capture);
    },
    addInitScript: async (script: (options: unknown) => void, options: unknown) => script(options),
    mainFrame: () => mainFrame,
  } as unknown as Page;
  const observed: RecoveryObservation[] = [];
  const { document, client, mutation } = fixture;
  try {
    Object.defineProperty(scope, "Worker", { value: FixtureWorker, configurable: true, writable: true });
    await installWireObserver(page, observation => observed.push(observation));
    const worker = new FixtureWorker();
    const wire = encodeBackboneWorkerRequest({
      kind: "send", documentId: document, clientInstanceId: client,
      message: { kind: "documentBackbone", message: encodeBackboneMessage({
        kind: "mutations", envelopes: Uint8Array.from(Buffer.from(fixture.causalEnvelopeBatchHex, "hex")),
      }) },
    });
    const exact = wire.slice();
    worker.postMessage({ wire }, [wire.buffer]);
    worker.dispatchEvent(new MessageEvent("message", { data: { wire: encodeBackboneWorkerResponse({
      kind: "event", documentId: document, clientInstanceId: client, event: { kind: "documentEditsStored", ids: [mutation] },
    }) } }));
    worker.dispatchEvent(Object.assign(new Event("error"), { message: shootingWorkerFailure }));
    expect(wire.byteLength).toBe(0);
    expect(outbound).toEqual([{ wire: exact }]);
    expect(observed.map(({ kind, order }) => [kind, order])).toEqual([["sent", 1], ["stored", 2], ["loss", 3]]);
  } finally {
    if (initialWorker) Object.defineProperty(scope, "Worker", initialWorker);
    else delete scope.Worker;
    if (initialReport) Object.defineProperty(scope, "reportShootingRecoveryWire", initialReport);
    else delete scope.reportShootingRecoveryWire;
  }
});

test("the browser key and parent document identity remain separate in the observed open", () => {
  const bytes = encodeBackboneWorkerRequest({
    kind: "open", documentId: fixture.document, clientInstanceId: fixture.client, schema: "shooting", actor: "fixture",
    actorIdentityGrant: { maximumItems: 1024, maximumCopyBytes: 65536, maximumCapacityBytes: 65536, maximumReleaseBytes: 65536, maximumDepth: 64 },
    bindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "library-row", epoch: 2 }],
  });
  expect(decodeObservation({ order: 1, kind: "sent", bytes: Array.from(bytes) })).toEqual({
    order: 1, kind: "opened", documentId: fixture.document, clientInstanceId: fixture.client, browserKey: "library-row",
  });
});

for (const row of fixture.cases) test(row.name, () => {
  using oracle = new Database(":memory:");
  oracle.run("CREATE TABLE acknowledgements (at INTEGER, document TEXT, client TEXT, mutation TEXT)");
  const { document, client, mutation } = fixture;
  const bytes = encodeBackboneWorkerRequest({
    kind: "send", documentId: document, clientInstanceId: client,
    message: { kind: "documentBackbone", message: encodeBackboneMessage({
      kind: "mutations", envelopes: Uint8Array.from(Buffer.from(fixture.causalEnvelopeBatchHex, "hex")),
    }) },
  });
  const sent = decodeObservation({ order: 1, kind: "sent", bytes: Array.from(bytes) });
  expect(sent).toEqual({ order: 1, kind: "sent", documentId: document, clientInstanceId: client, ids: [mutation] });
  if (sent?.kind !== "sent") throw new Error("Missing send observation");
  const entries: RecoveryObservation[] = [sent, { order: 3, kind: "loss" }];
  for (const acknowledgement of row.acknowledgements) {
    const owner = acknowledgement.document ?? document;
    const recipient = acknowledgement.client ?? client;
    const id = acknowledgement.mutation ?? mutation;
    oracle.run("INSERT INTO acknowledgements VALUES (?,?,?,?)", [acknowledgement.order, owner, recipient, id]);
    const frame = encodeBackboneWorkerResponse({
      kind: "event", documentId: owner, clientInstanceId: recipient, event: { kind: "documentEditsStored", ids: [id] },
    });
    const event = decodeObservation({ order: acknowledgement.order, kind: "received", bytes: Array.from(frame) });
    if (!event) throw new Error("Missing acknowledgement observation");
    entries.push(event);
  }
  const independent = oracle.query("SELECT at FROM acknowledgements WHERE at > 1 AND at < 3 AND document = ? AND client = ? AND mutation = ?")
    .get(document, client, mutation) === null;
  expect(independent).toBe(row.inFlight);
  expect(inFlightAtLoss(entries, sent)).toEqual(row.inFlight ? { sent: 1, loss: 3, outstanding: [mutation] } : undefined);
});
