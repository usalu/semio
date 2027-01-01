/** 🧪️ The durable outbox under the worker's own relay, ack and restore code, against its fixture: an in-repo IndexedDB double
 * and lock manager, with `ajv` for the stored records. */
import { afterAll, beforeAll, expect, test } from "bun:test";
import Ajv from "ajv";

import { IndexedDbDouble } from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import replayLaw from "./replay-order.json" with { type: "json" };
import recoveryNotice from "./🧫️fixtures/recovery-notice.json" with { type: "json" };
import releasePreflight from "./🧫️fixtures/release-preflight.json" with { type: "json" };
import releasePreflightSchema from "./🧫️fixtures/release-preflight-schema.json" with { type: "json" };
import recoveryNoticeSchema from "./🧫️fixtures/recovery-notice-schema.json" with { type: "json" };
import { durableOutbox, OUTBOX_DATABASE_NAME as DATABASE, OUTBOX_STORE, replayOrder } from "../🗄️durable/🟦️.ts";
import schema from "../🗄️durable/🧬️schema/🔣️.json";
import { authorityBody, hubSubmit, openTab, signIn, type HubOperation, type Tab } from "./🧰️harness/🟦️.ts";
import discard from "./🧫️fixtures/scoped-discard.json";
import fixture from "./🧫️fixtures/🔣️.json";
import { newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { relayMutationsToHub } from "../../🛰️hub-relay/🟦️.ts";
import { restoreFolderOutbox } from "../🔁️restore/🟦️.ts";
import { releaseDocumentBackboneOwnership, durableOutboxBound, bindDurableOutbox } from "../🟦️.ts";

const held = new Set<string>();
const locks = {
  async request<T>(name: string, options: LockOptions | LockGrantedCallback<T>, callback?: LockGrantedCallback<T>): Promise<T> {
    const body = typeof options === "function" ? options : callback!;
    if (held.has(name)) {
      if (typeof options !== "function" && options.ifAvailable) return body(null);
      throw new Error("unexpected blocking lock request");
    }
    held.add(name);
    try {
      return await body({ name, mode: "exclusive" });
    } finally {
      held.delete(name);
    }
  },
  async query() {
    return { held: [...held].map((name) => ({ name, mode: "exclusive" as const, clientId: "test" })) };
  },
};
let double = new IndexedDbDouble();
let user = "user-one";
const original = { fetch: globalThis.fetch, indexedDB: globalThis.indexedDB, locks: navigator.locks };
beforeAll(() => {
  globalThis.indexedDB = { open: (name: string, version: number) => double.factory.open(name, version) } as IDBFactory;
  Object.defineProperty(navigator, "locks", { configurable: true, value: locks });
  globalThis.fetch = (async () => new Response(authorityBody(user))) as unknown as typeof fetch;
  signIn();
});
afterAll(() => {
  globalThis.fetch = original.fetch;
  globalThis.indexedDB = original.indexedDB;
  Object.defineProperty(navigator, "locks", { configurable: true, value: original.locks });
});

const disk = () => double.rows(DATABASE, OUTBOX_STORE).map((row) => row.id as string);
const turn = () => new Promise((resolve) => setTimeout(resolve, 20));
const reset = async () => {
  await turn();
  for (const row of double.rows(DATABASE, OUTBOX_STORE)) await durableOutbox({ factory: double.factory }).clear(row.user as string);
};

for (const scenario of fixture.scenarios)
  test(scenario.name, async () => {
    await reset();
    const tabs = new Map<string, Tab>(), log: HubOperation[] = [];
    for (const step of scenario.steps as Record<string, string & string[]>[]) {
      const [verb, argument] = Object.entries(step)[0]!;
      if (verb === "open") tabs.set(argument, openTab());
      else if (verb === "edit") tabs.get(argument[0]!)!.edit(argument[1]!, argument.slice(2));
      else if (verb === "online") await tabs.get(argument)!.online();
      else if (verb === "offline") tabs.get(argument)!.state.socket = null;
      else if (verb === "die") await tabs.get(argument)!.close();
      else if (verb === "commit") expect(hubSubmit(log, tabs.get(argument)!.inFlight())).toBe(true);
      else {
        if (verb === "acknowledge") expect(hubSubmit(log, tabs.get(argument)!.inFlight())).toBe(true);
        await tabs.get(argument)!.acknowledge(verb === "refuse");
      }
      for (const tab of tabs.values()) await tab.settled();
      await turn();
    }
    expect(log.map((operation) => operation.id)).toEqual(scenario.hub);
    expect(disk()).toEqual(scenario.disk);
    const ajv = new Ajv();
    for (const row of double.rows(DATABASE, OUTBOX_STORE)) expect(ajv.validate(schema, row)).toBe(true);
    for (const tab of tabs.values()) await tab.close();
  });

test("writes are strict and records match the schema", async () => {
  await reset();
  const tab = openTab();
  await tab.online();
  tab.state.socket = null;
  tab.edit("e1");
  await tab.settled();
  const ajv = new Ajv();
  for (const row of double.rows(DATABASE, OUTBOX_STORE)) expect(ajv.validate(schema, row)).toBe(true);
  expect(double.trace.filter((entry) => entry.mode === "readwrite" && entry.stores.includes(OUTBOX_STORE)).every((entry) => entry.durability === "strict")).toBe(true);
  await tab.close();
});

test("two tabs reconnecting at once claim a dead tab's edits once", async () => {
  await reset();
  const dead = openTab();
  await dead.online();
  dead.state.socket = null;
  dead.edit("e1");
  dead.edit("e2");
  await dead.close();
  await turn();
  const first = openTab(), second = openTab();
  await Promise.all([first.online(), second.online()]);
  expect([...first.inFlight(), ...first.state.outbox].length + [...second.inFlight(), ...second.state.outbox].length).toBe(2);
  await first.close();
  await second.close();
});

test("a folder document's unwritten edit returns after a reload and leaves once the folder acknowledged it", async () => {
  await reset();
  const open = () => {
    const state = newArtifactState({ documentId: "local", actor: "person", schema: "fixture.schema", bindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: "/fixture" }] } as never, "local/local", { postMessage: () => undefined, close: () => undefined } as never, crypto.randomUUID());
    state.folderBootstrapped = true;
    return state;
  };
  const edit = { id: "f1", actor: "person", document: "local", schemaVersion: "fixture.schema", deps: [], payloadHash: "0", diff: { schemaId: "fixture.schema", payload: { value: 1 } }, inverse: { targetOperation: "f1", inverseDiff: { schemaId: "fixture.schema", payload: null }, baseVersion: 0, dependencies: [], undoPolicy: "exactBaseOnly" as const } };
  const before = open();
  await restoreFolderOutbox(before);
  relayMutationsToHub(before, [edit]);
  await durableOutboxBound(before)!.settled();
  before.docAbort.abort();
  await turn();
  const after = open();
  await restoreFolderOutbox(after);
  expect(after.pendingMutations.map((envelope) => envelope.id)).toEqual(["f1"]);
  releaseDocumentBackboneOwnership(after, after.pendingMutations);
  await durableOutboxBound(after)!.settled();
  expect(disk()).toEqual([]);
  after.docAbort.abort();
});

test("an original import survives a reload as a whole or not at all, behind the edits made before it", async () => {
  await reset();
  const cut = openTab();
  await cut.online();
  cut.state.socket = null;
  const count = await cut.importOriginal("half", 200_000, 2);
  await cut.settled();
  expect([count > 2, disk()]).toEqual([true, []]);
  await cut.close();
  const before = openTab();
  await before.online();
  before.state.socket = null;
  before.edit("e1");
  const parts = await before.importOriginal("import", 200_000);
  await before.settled();
  expect(disk()).toEqual(["e1", "import-row"]);
  await before.close();
  await turn();
  const after = openTab();
  await after.online();
  expect([after.inFlight().map((row) => row.id), after.atomicFlight(), after.restoredAtomicParts()]).toEqual([["e1"], undefined, parts]);
  await after.acknowledge();
  expect(after.atomicFlight()?.parts).toBe(parts);
  after.answerAtomic();
  await after.settled();
  await turn();
  expect([disk(), after.state.pendingDocumentBackboneBytes, after.state.pendingDocumentBackboneMessages]).toEqual([[], 0, 0]);
  await after.close();
});

test("a refused import leaves the durable outbox", async () => {
  await reset();
  const tab = openTab();
  await tab.online();
  await tab.importOriginal("refused", 1_000);
  await tab.settled();
  expect(disk()).toEqual(["refused-row"]);
  tab.answerAtomic(true);
  await tab.settled();
  expect(disk()).toEqual([]);
  await tab.close();
});

test("another user and another document see nothing, and sign-out discards", async () => {
  await reset();
  const mine = openTab();
  await mine.online();
  mine.state.socket = null;
  mine.edit("e1");
  await mine.close();
  await turn();
  const elsewhere = openTab("other");
  await elsewhere.online();
  expect(elsewhere.inFlight()).toEqual([]);
  const outbox = durableOutbox({ factory: double.factory });
  expect(await outbox.writer({ user: "user-two", document: "hub/space/document" }).adopt()).toEqual([]);
  expect(await outbox.clear("user-two")).toBe(0);
  expect(await outbox.clear(user)).toBe(1);
  expect(disk()).toEqual([]);
  await elsewhere.close();
});

test("a full quota keeps the edit, tells the user and stores it once there is room", async () => {
  await reset();
  const tab = openTab();
  await tab.online();
  tab.state.socket = null;
  double.quota = 10;
  tab.edit("e1");
  await tab.settled();
  expect(tab.notices.at(-1)).toBe("edit-not-stored");
  expect([disk(), tab.state.outbox.length]).toEqual([[], 1]);
  double.quota = Number.POSITIVE_INFINITY;
  tab.edit("e2");
  await tab.settled();
  expect(disk()).toEqual(["e1", "e2"]);
  expect(tab.notices.at(-1)).toBeUndefined();
  await tab.close();
});

const draftRows = (local: IndexedDbDouble) => local.rows(DATABASE, OUTBOX_STORE).filter(row => typeof row.sequence === "number");

test("blobs are pinned before the entry is written and released after it is removed", async () => {
  const order: string[] = [], local = new IndexedDbDouble();
  const blobs = {
    pin: async (holder: string) => void order.push(`pin ${holder} with ${draftRows(local).length} entries`),
    acknowledge: async (holder: string) => (order.push(`release ${holder} with ${draftRows(local).length} entries`), { released: 1, retained: 0 }),
  };
  const writer = durableOutbox({ factory: local.factory, blobs: blobs as never }).writer({ user: "u", document: "d" });
  writer.append([{ id: "e1", dependencies: [], payload: 1, blobs: [{ hash: "h", mediaType: "", bytes: new Uint8Array(1) }] }]);
  await writer.settled();
  const [row] = draftRows(local);
  const validate = new Ajv().compile(schema);
  expect(validate(row)).toBe(true);
  expect(validate({ ...row, pinned: false })).toBe(false);
  expect(validate({ ...row, pinHolder: "u/d/e1" })).toBe(false);
  const holder = row!.pinHolder;
  writer.remove(["e1"]);
  await writer.settled();
  expect(order).toEqual([`pin ${holder} with 0 entries`, `release ${holder} with 0 entries`]);
});

test("replay order keeps write order except across dependencies", () => {
  const entry = (id: string, ...dependencies: string[]) => ({ id, dependencies });
  expect(replayOrder([entry("c", "b"), entry("x"), entry("b", "a"), entry("a"), entry("y", "gone")]).map((row) => row.id)).toEqual(["a", "b", "c", "x", "y"]);
});

test("discarding unreplayed edits only removes the claimed rows of one document and user", async () => {
  const local = new IndexedDbDouble(), pins = new Set<string>();
  const blobs = {
    async pin(holder: string) { pins.add(holder); },
    async acknowledge(holder: string) { pins.delete(holder); return { released: 1, retained: 0 }; },
  };
  const box = durableOutbox({ factory: local.factory, blobs: blobs as never });
  const edit = (id: string) => ({ id, dependencies: [], payload: id, blobs: [{ hash: id, bytes: new Uint8Array(1) }] });
  const writers = [discard.scope, discard.scope, ...discard.otherScopes].map(scope => box.writer(scope));
  for (const [index, id] of ["lost", ...discard.retained].entries()) {
    writers[index]!.append([edit(id)]);
    await writers[index]!.settled();
  }
  const through = Number(draftRows(local)[0]!.sequence);
  writers[0]!.append([edit("later")]);
  await writers[0]!.settled();
  const expectedPins = draftRows(local).slice(1).map(row => row.pinHolder);
  await box.discard({ ...discard.scope, writer: writers[0]!.writer, through });
  expect(draftRows(local).map(row => row.id)).toEqual([...discard.retained, "later"]);
  expect([...pins]).toEqual(expectedPins);
  await expect(box.discard(discard.scope as never)).rejects.toThrow("unreplayed draft selection");
  expect(draftRows(local).map(row => row.id)).toEqual([...discard.retained, "later"]);
  for (const writer of writers) await writer.close();
});


test("durable replay preserves the exact order of existing dependency cases", () => {
  for (const { entries, order } of replayLaw.cases) {
    expect(replayOrder([...entries, entries[0]!]).map(entry => entry.label)).toEqual(order);
  }
});

test("durable replay inspects each dependency once in a wide edit", () => {
  const prior = Array.from({ length: replayLaw.wideDependencyCount }, (_, index) => ({ id: String(index), dependencies: [] as string[] }));
  let reads = 0;
  const dependencies = new Proxy(prior.map(entry => entry.id), {
    get(target, key, receiver) {
      if (typeof key === "string" && /^[0-9]+$/u.test(key)) reads++;
      return Reflect.get(target, key, receiver);
    },
  });
  const result = replayOrder([{ id: "last", dependencies }, ...prior]);
  expect(result.map(entry => entry.id)).toEqual([...prior.map(entry => entry.id), "last"]);
  expect(reads).toBe(replayLaw.wideDependencyCount);
});


test("a write admitted during the storage recovery notice is drained", async () => {
  expect(new Ajv().validate(recoveryNoticeSchema, recoveryNotice)).toBe(true);
  const local = new IndexedDbDouble();
  const outbox = durableOutbox({ factory: local.factory });
  let recovered = false;
  const writer = outbox.writer({ user: "recovery", document: "document" }, state => {
    if (!state.fault && !recovered) {
      recovered = true;
      writer.append([{ id: recoveryNotice.duringNotice, dependencies: [], payload: {} }]);
    }
  });
  local.quota = 0;
  writer.append([{ id: recoveryNotice.first, dependencies: [], payload: {} }]);
  await writer.settled();
  local.quota = Number.POSITIVE_INFINITY;
  writer.append([{ id: recoveryNotice.afterRecovery, dependencies: [], payload: {} }]);
  await writer.settled();
  expect(recovered).toBe(true);
  expect(draftRows(local).map(row => row.id)).toEqual(recoveryNotice.expected);
  await writer.close();
});


test("a removal admitted during the recovery notice is drained", async () => {
  const local = new IndexedDbDouble();
  const outbox = durableOutbox({ factory: local.factory });
  let recovered = false;
  const writer = outbox.writer({ user: "recovery-removal", document: "document" }, state => {
    if (!state.fault && !recovered) {
      recovered = true;
      queueMicrotask(() => writer.remove([recoveryNotice.first]));
    }
  });
  local.quota = 0;
  writer.append([{ id: recoveryNotice.first, dependencies: [], payload: {} }]);
  await writer.settled();
  local.quota = Number.POSITIVE_INFINITY;
  writer.append([{ id: recoveryNotice.afterRecovery, dependencies: [], payload: {} }]);
  await writer.settled();
  expect(recovered).toBe(true);
  expect(draftRows(local).map(row => row.id)).toEqual([recoveryNotice.afterRecovery]);
  await writer.close();
});


test("invalid release accounting retains the same durable row and permits a later valid release", async () => {
  expect(new Ajv().validate(releasePreflightSchema, releasePreflight)).toBe(true);
  for (const law of releasePreflight.cases) {
    const local = new IndexedDbDouble();
    const outbox = durableOutbox({ factory: local.factory });
    const writer = outbox.writer({ user: "release", document: law.name });
    const state = newArtifactState({ documentId: law.name, actor: "person", schema: "fixture.schema", bindings: [] } as never, "local/local", { postMessage() {} } as never);
    bindDurableOutbox(state, writer);
    const envelope = { id: "local" } as never;
    const retained = { envelope: { mutation_id: "exact" }, bytes: law.retainedBytes, messages: law.retainedMessages } as never;
    writer.append([{ id: "exact", dependencies: [], payload: {} }]);
    await writer.settled();
    state.exactLocalEnvelopes.set(envelope, retained);
    state.pendingDocumentBackboneBytes = law.bytes;
    state.pendingDocumentBackboneMessages = law.messages;
    expect(() => releaseDocumentBackboneOwnership(state, [envelope, envelope])).toThrow();
    await writer.settled();
    expect(draftRows(local).map(row => row.id)).toEqual(["exact"]);
    expect(state.exactLocalEnvelopes.get(envelope)).toBe(retained);
    expect([state.pendingDocumentBackboneBytes, state.pendingDocumentBackboneMessages]).toEqual([law.bytes, law.messages]);
    state.pendingDocumentBackboneBytes = law.retainedBytes;
    state.pendingDocumentBackboneMessages = law.retainedMessages;
    releaseDocumentBackboneOwnership(state, [envelope, envelope]);
    await writer.settled();
    expect(draftRows(local)).toEqual([]);
    expect(state.exactLocalEnvelopes.has(envelope)).toBe(false);
    expect([state.pendingDocumentBackboneBytes, state.pendingDocumentBackboneMessages]).toEqual([0, 0]);
    await writer.close();
  }
});


test("a closed writer cannot release retained in-memory ownership", async () => {
  const local = new IndexedDbDouble();
  const writer = durableOutbox({ factory: local.factory }).writer({ user: "closed-release", document: "document" });
  const state = newArtifactState({ documentId: "document", actor: "person", schema: "fixture.schema", bindings: [] } as never, "local/local", { postMessage() {} } as never);
  const envelope = { id: "local" } as never;
  const retained = { envelope: { mutation_id: "exact" }, bytes: 3, messages: 1 } as never;
  bindDurableOutbox(state, writer);
  writer.append([{ id: "exact", dependencies: [], payload: {} }]);
  await writer.settled();
  await writer.close();
  state.exactLocalEnvelopes.set(envelope, retained);
  state.pendingDocumentBackboneBytes = 3;
  state.pendingDocumentBackboneMessages = 1;
  expect(() => releaseDocumentBackboneOwnership(state, [envelope])).toThrow();
  expect(draftRows(local).map(row => row.id)).toEqual(["exact"]);
  expect(state.exactLocalEnvelopes.get(envelope)).toBe(retained);
  expect([state.pendingDocumentBackboneBytes, state.pendingDocumentBackboneMessages]).toEqual([3, 1]);
});
