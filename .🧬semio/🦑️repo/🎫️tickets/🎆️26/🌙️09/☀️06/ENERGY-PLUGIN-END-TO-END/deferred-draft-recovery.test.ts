import { expect, test } from "bun:test";
import { recoveryIndexedDbV1 } from "./recovery-idb-fixture.ts";
import fixture from "./predecessor-current-outbox.fixture.json";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import blobLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🧫️fixtures/🔣️.json";
import { durableOutbox } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { restoreFolderOutbox } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🔁️restore/🟦️.ts";
import { saveFailureTextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { durableOutboxBound } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { documentSharingKeyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️sharing-key/🟦️.ts";

test("the mounted worker reports deferred drafts without deleting them or claiming the document is saved", async () => {
  const { IDBFactory } = await recoveryIndexedDbV1();
  const factory = new IDBFactory(), oldFactory = globalThis.indexedDB, oldLocks = Object.getOwnPropertyDescriptor(navigator, "locks");
  globalThis.indexedDB = factory;
  Object.defineProperty(navigator, "locks", { configurable: true, value: undefined });
  const state = newArtifactState({ documentId: fixture.scope.document, schema: "test.document", actor: "actor", bindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "deferred-drafts" }], watchExternal: false } as never, "deferred-draft-recovery", new BroadcastChannel("deferred-draft-recovery"), "current");
  const outbox = durableOutbox({ factory });
  const old = outbox.writer({ user: "local", document: documentSharingKeyV1(state.config.bindings, state.runtimeKey) });
  state.folderBootstrapped = true;
  artifacts.set(state.runtimeKey, state);
  setWorkerPostTestSink(() => {});
  try {
    old.append([{ id: fixture.before, dependencies: [], payload: { exact: fixture.before } }]);
    await old.settled();
    const store = browserBlobStore({ factory });
    const retired = durableOutbox({ factory, blobs: store }).writer({ user: "retired-session", document: fixture.scope.document });
    const { seed, length, hash } = blobLaw.blobs.a;
    const bytes = Uint8Array.from({ length }, (_, i) => (seed * 31 + i * 7 + (i >> 8)) % 256);
    retired.append([{ id: fixture.late, dependencies: [], payload: fixture.late, blobs: [{ hash, bytes, mediaType: "application/octet-stream" }] }]);
    await retired.settled();
    await retired.close();
    expect(await outbox.clear("retired-session")).toBe(1);
    expect(await store.holders()).toHaveLength(1);
    await restoreFolderOutbox(state);
    const deadline = AbortSignal.timeout(3_000);
    while ((await store.holders()).length) deadline.throwIfAborted();
    const failure = state.status.writeFailure!;
    expect(failure.code).toBe("draft-recovery-deferred");
    expect(state.status.persisted).toBe(false);
    expect(saveFailureTextV1(failure, "en")).toBe(fixture.deferredText.en);
    expect(saveFailureTextV1(failure, "de")).toBe(fixture.deferredText.de);
    expect(await outbox.count("local")).toBe(1);
    expect(state.pendingMutations).toEqual([]);

    const writer = durableOutboxBound(state)!;
    writer.append([{ id: fixture.current, dependencies: [], payload: { exact: fixture.current } }]);
    await writer.settled();
    expect(state.status.writeFailure).toEqual(failure);
    expect(await outbox.count("local")).toBe(2);
  } finally {
    await durableOutboxBound(state)?.close();
    await old.close();
    artifacts.delete(state.runtimeKey);
    state.channel.close();
    setWorkerPostTestSink(null);
    globalThis.indexedDB = oldFactory;
    if (oldLocks) Object.defineProperty(navigator, "locks", oldLocks);
    else Reflect.deleteProperty(navigator, "locks");
  }
});
