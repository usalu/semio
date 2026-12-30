import { validateScene } from "./engine.mjs";
import { applyRoomEvent, changeBetweenScenes } from "./room-domain.mjs";

const undoLimit = 64;
const checkpointInterval = 24;
const changed = "room.changed";
const edited = "room.edited";
const undone = "room.undone";
const redone = "room.redone";

function validScene(scene) {
  return validateScene(scene).length === 0;
}

function appendScene(model, revision, scene) {
  return { revision, scene, undo: [...model.undo, model.scene].slice(-undoLimit), redo: [] };
}

function advance(model, event) {
  switch (event?.kind) {
    case changed:
      if (!validScene(event.scene)) return null;
      return appendScene(model, model.revision + 1, event.scene);
    case edited: {
      const next = applyRoomEvent(model, event.event);
      return next ? appendScene(model, next.revision, next.scene) : null;
    }
    case undone:
      if (!model.undo.length) return null;
      return { revision: model.revision + 1, scene: model.undo.at(-1), undo: model.undo.slice(0, -1), redo: [...model.redo, model.scene] };
    case redone:
      if (!model.redo.length) return null;
      return { revision: model.revision + 1, scene: model.redo.at(-1), undo: [...model.undo, model.scene].slice(-undoLimit), redo: model.redo.slice(0, -1) };
    default:
      return null;
  }
}

function openRecord(serialized) {
  const record = JSON.parse(serialized);
  const start = record?.checkpoint;
  if (
    record?.version !== 1 ||
    !Number.isSafeInteger(start?.revision) ||
    start.revision < 0 ||
    !Array.isArray(record.events) ||
    record.events.length >= checkpointInterval ||
    !validScene(start.scene) ||
    !Array.isArray(start.undo) ||
    !Array.isArray(start.redo) ||
    start.undo.length + start.redo.length > undoLimit ||
    !start.undo.every(validScene) ||
    !start.redo.every(validScene)
  ) {
    throw new Error("Invalid room journal checkpoint.");
  }
  let model = start;
  for (const event of record.events) {
    model = advance(model, event);
    if (!model) throw new Error("Invalid room journal event.");
  }
  if (!Number.isSafeInteger(record.revision) || model.revision !== record.revision) throw new Error("Invalid room journal revision.");
  return [record, model];
}

/** 🤝️ Projects revisioned room events inside the durable store's atomic transaction. */
export function createRoomJournal(initialScene, { store } = {}) {
  const initial = { revision: 0, scene: structuredClone(initialScene), undo: [], redo: [] };
  const empty = { raw: null, model: initial, record: { version: 1, revision: 0, checkpoint: initial, events: [] } };
  let head = empty;
  let durable = Boolean(store);

  function decode(raw) {
    if (raw === head.raw) return head;
    if (raw === null) return empty;
    const [record, model] = openRecord(raw);
    return { raw, record, model };
  }

  function adopt(next) {
    if (next.model.revision >= head.model.revision) head = next;
  }

  function snapshot() {
    const { model } = head;
    return {
      revision: model.revision,
      scene: structuredClone(model.scene),
      canUndo: model.undo.length > 0,
      canRedo: model.redo.length > 0,
      durable,
    };
  }

  function revise(base, expectedRevision, event) {
    const { record, model } = base;
    if (expectedRevision !== model.revision || !Number.isSafeInteger(model.revision + 1)) return { accepted: false, state: base };
    let command = { kind: event?.kind };
    if (event?.kind === changed) {
      const scene = structuredClone(event.scene);
      const change = changeBetweenScenes(model.scene, scene);
      command = change ? { kind: edited, event: { revision: model.revision + 1, change } } : { kind: changed, scene };
    }
    const next = advance(model, command);
    if (!next) return { accepted: false, state: base };
    const events = [...record.events, command];
    const replacement = events.length >= checkpointInterval
      ? { version: 1, revision: next.revision, checkpoint: next, events: [] }
      : { ...record, revision: next.revision, events };
    return {
      accepted: true,
      state: { raw: JSON.stringify(replacement), record: replacement, model: next },
    };
  }

  return {
    read: snapshot,
    async refresh() {
      if (durable) {
        try {
          const raw = await store.read();
          if (durable) adopt(decode(raw));
        } catch {
          durable = false;
        }
      }
      return snapshot();
    },
    async submit(expectedRevision, event) {
      let base;
      if (durable) {
        try {
          const outcome = await store.transact((raw) => {
            base = decode(raw);
            const value = revise(base, expectedRevision, event);
            return { value, serialized: value.accepted ? value.state.raw : undefined };
          });
          adopt(outcome.state);
          return { accepted: outcome.accepted, snapshot: snapshot() };
        } catch {
          if (base) adopt(base);
          durable = false;
        }
      }
      const result = revise(head, expectedRevision, event);
      adopt(result.state);
      return { accepted: result.accepted, snapshot: snapshot() };
    },
  };
}
