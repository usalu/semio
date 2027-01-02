import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createDefaultScene } from "./engine.mjs";
import { createRoomJournal } from "./room-journal.mjs";

function sharedServices() {
  let serialized = null;
  let current = Promise.resolve();
  return {
    store: {
      read: async () => serialized,
      transact(update) {
        const result = current.then(() => {
          const outcome = update(serialized);
          if (outcome.serialized !== undefined) serialized = outcome.serialized;
          return outcome.value;
        });
        current = result.catch(() => {});
        return result;
      },
    },
    set: (raw) => { serialized = raw; },
  };
}

const sceneWithWidth = (width) => {
  const scene = createDefaultScene();
  scene.room.width = width;
  return scene;
};
const replace = (width) => ({ kind: "room.changed", scene: sceneWithWidth(width) });

test("serializes mutations across sessions and declines a stale write", async () => {
  const services = sharedServices();
  const first = createRoomJournal(createDefaultScene(), services);
  const second = createRoomJournal(createDefaultScene(), services);
  assert.equal(first.read().revision, 0);
  assert.equal(second.read().revision, 0);
  const [accepted, conflict] = await Promise.all([first.submit(0, replace(12)), second.submit(0, replace(15))]);
  assert.equal(accepted.accepted, true);
  assert.equal(conflict.accepted, false);
  assert.equal(conflict.snapshot.revision, 1);
  assert.equal(conflict.snapshot.scene.room.width, 12);
  assert.equal(first.read().scene.room.width, 12);
  assert.equal(second.read().scene.room.width, 12);
  const undone = await second.submit(1, { kind: "room.undone" });
  assert.equal(undone.snapshot.scene.room.width, 10);
  assert.equal((await first.refresh()).canRedo, true);
  assert.equal((await first.submit(2, { kind: "room.redone" })).snapshot.scene.room.width, 12);
  assert.equal(JSON.parse(await services.store.read()).events.length, 3);
});

test("checkpointed history replays after reload and bounds the undo window", async () => {
  const services = sharedServices();
  const first = createRoomJournal(createDefaultScene(), services);
  for (let index = 0; index < 70; index += 1) {
    const next = await first.submit(index, replace(index + 11));
    assert.equal(next.accepted, true);
  }
  const record = JSON.parse(await services.store.read());
  assert.ok(record.checkpoint.revision > 0);
  assert.ok(record.events.length < 32);
  const reopened = createRoomJournal(createDefaultScene(), services);
  assert.equal((await reopened.refresh()).scene.room.width, 80);
  for (let index = 0; index < 64; index += 1) {
    const undone = await reopened.submit(70 + index, { kind: "room.undone" });
    assert.equal(undone.accepted, true);
  }
  assert.equal(reopened.read().scene.room.width, 16);
  assert.equal((await reopened.submit(134, { kind: "room.undone" })).accepted, false);
});

test("invalid events and storage errors do not overwrite durable data", async () => {
  const services = sharedServices();
  const room = createRoomJournal(createDefaultScene(), services);
  assert.equal((await room.submit(0, replace(-1))).accepted, false);
  assert.equal(await services.store.read(), null);
  const privateRoom = createRoomJournal(createDefaultScene(), {});
  const result = await privateRoom.submit(0, replace(11));
  assert.equal(result.accepted, true);
  assert.equal(result.snapshot.durable, false);
  assert.equal(result.snapshot.scene.room.width, 11);
  const corrupted = '{"version":1,"revision":7}';
  services.set(corrupted);
  assert.equal((await room.refresh()).durable, false);
  assert.equal((await room.submit(0, replace(12))).accepted, true);
  assert.equal(await services.store.read(), corrupted);
});

test("uses a replayable stable-id event for one edit and a snapshot for a composite edit", async () => {
  const services = sharedServices();
  const scene = createDefaultScene();
  const room = createRoomJournal(scene, services);
  const next = structuredClone(scene);
  next.sources[0].power = 2.5;
  assert.equal((await room.submit(0, { kind: "room.changed", scene: next })).accepted, true);
  let events = JSON.parse(await services.store.read()).events;
  assert.deepEqual(events[0], { kind: "room.edited", event: { revision: 1, change: { type: "setSourcePower", id: scene.sources[0].id, power: 2.5 } } });
  next.room.width = 15;
  next.room.boundaries.left[0] = 0.6;
  assert.equal((await room.submit(1, { kind: "room.changed", scene: next })).accepted, true);
  events = JSON.parse(await services.store.read()).events;
  assert.deepEqual(events[1], { kind: "room.changed", scene: next });
  assert.deepEqual((await createRoomJournal(scene, services).refresh()).scene, next);
});

test("an explicit envelope fit persists, replays, rejects stale writes and undoes", async () => {
  const services = sharedServices(), scene = createDefaultScene();
  const first = createRoomJournal(scene, services), second = createRoomJournal(scene, services);
  const change = { type: "fitEnvelope", width: 15, depth: 6, height: 4 };
  const event = { kind: "room.edited", event: { revision: 1, change } };
  const result = await first.submit(0, event);
  assert.equal(result.accepted, true);
  assert.deepEqual(JSON.parse(await services.store.read()).events, [event]);
  assert.equal((await second.submit(0, event)).accepted, false);
  assert.deepEqual((await createRoomJournal(scene, services).refresh()).scene, result.snapshot.scene);
  assert.deepEqual((await first.submit(1, { kind: "room.undone" })).snapshot.scene, scene);
});

test("an older asynchronous refresh cannot overwrite the latest accepted revision", async () => {
  const { store } = sharedServices();
  const first = createRoomJournal(createDefaultScene(), { store });
  await first.submit(0, replace(12));
  const staleRecord = await store.read();
  let resolveRead;
  const local = createRoomJournal(createDefaultScene(), {
    store: { ...store, read: () => new Promise((resolve) => { resolveRead = resolve; }) },
  });
  const slowRefresh = local.refresh();
  assert.equal((await local.submit(1, replace(16))).snapshot.revision, 2);
  resolveRead(staleRecord);
  assert.equal((await slowRefresh).revision, 2);
  assert.equal(local.read().scene.room.width, 16);
});

test("a failed refresh can recover storage before accepting a new room edit", async () => {
  const { store } = sharedServices();
  const writer = createRoomJournal(createDefaultScene(), { store });
  await writer.submit(0, replace(12));
  let online = false;
  const room = createRoomJournal(createDefaultScene(), {
    store: { ...store, read: async () => {
      if (!online) throw new Error("Database unavailable.");
      return store.read();
    } },
  });
  assert.equal((await room.refresh()).durable, false);
  online = true;
  const stale = await room.submit(0, replace(16));
  assert.equal(stale.accepted, false);
  assert.equal(stale.snapshot.durable, true);
  assert.equal(stale.snapshot.scene.room.width, 12);
  assert.equal((await room.submit(1, replace(16))).snapshot.revision, 2);
  assert.equal((await writer.refresh()).scene.room.width, 16);
});

test("recovered storage does not replace unpersisted room edits", async () => {
  const { store } = sharedServices();
  let online = false;
  const room = createRoomJournal(createDefaultScene(), {
    store: { ...store, transact: (apply) => online ? store.transact(apply) : Promise.reject(new Error("Database unavailable.")) },
  });
  assert.equal((await room.submit(0, replace(13))).snapshot.durable, false);
  const writer = createRoomJournal(createDefaultScene(), { store });
  await writer.submit(0, replace(14));
  await writer.submit(1, replace(15));
  online = true;
  const current = await room.refresh();
  assert.equal(current.durable, false);
  assert.equal(current.scene.room.width, 13);
  assert.equal((await writer.refresh()).scene.room.width, 15);
});


test("unsaved room history reconnects once when the stored revision is unchanged", async () => {
  const { store } = sharedServices();
  const law = JSON.parse(readFileSync(new URL("./room-recovery.fixture.json", import.meta.url), "utf8"));
  const writer = createRoomJournal(createDefaultScene(), { store });
  await writer.submit(0, replace(law.firstWidth));
  let online = true;
  const published = [];
  const room = createRoomJournal(createDefaultScene(), {
    store: { ...store, transact: (apply) => online ? store.transact(apply) : Promise.reject(new Error("Database unavailable.")) },
    onRecovery: (revision) => published.push(revision),
  });
  await room.refresh();
  online = false;
  for (const [index, width] of law.pendingWidths.entries()) {
    const edited = await room.submit(index + 1, replace(width));
    assert.equal(edited.accepted, true);
    assert.equal(edited.snapshot.durable, false);
  }
  assert.equal((await writer.refresh()).revision, 1);
  online = true;
  for (const snapshot of await Promise.all([room.refresh(), room.refresh()])) {
    assert.equal(snapshot.durable, true);
    assert.equal(snapshot.revision, law.recoveredRevision);
  }
  assert.deepEqual(published, [law.recoveredRevision]);
  assert.equal((await writer.refresh()).scene.room.width, law.pendingWidths.at(-1));
  assert.equal((await writer.submit(law.recoveredRevision, { kind: "room.undone" })).snapshot.scene.room.width, law.pendingWidths.at(-2));
});
