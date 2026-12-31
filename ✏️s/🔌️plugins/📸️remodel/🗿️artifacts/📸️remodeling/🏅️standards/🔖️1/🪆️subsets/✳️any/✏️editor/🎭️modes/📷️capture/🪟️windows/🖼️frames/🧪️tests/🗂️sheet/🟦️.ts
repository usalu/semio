/** 🗂️ The sheet placement vectors against d3-scale's point scale. */
import { expect, test } from "bun:test";
import { scalePoint } from "d3-scale";
import { createActor, createMachine } from "xstate";
import status from "./🔣️run-status.json";
import fixture from "./🗂️sheet.json";

const centred = (count: number, step: number) => scalePoint<number>().domain(Array.from({ length: count }, (_, at) => at)).range([(-(count - 1) * step) / 2, ((count - 1) * step) / 2]);

test("the fixture cells are a centred d3 point grid", () => {
  for (const { at, count, centre } of fixture.cases) {
    const columns = Math.ceil(Math.sqrt(count));
    const rows = Math.ceil(count / columns);
    const x = columns === 1 ? 0 : centred(columns, 168)(at % columns)!;
    const y = rows === 1 ? 0 : centred(rows, 128)(Math.floor(at / columns))!;
    expect([x + 0, y + 0]).toEqual(centre);
  }
});

test("the reconstruction status fixture keeps terminal faults visible and retryable", () => {
  const operation = createMachine({
    initial: "idle",
    states: {
      idle: { tags: ["start"] },
      starting: { tags: ["toolRunAbort"] },
      running: { tags: ["toolRunAbort"] },
      paused: { tags: ["toolRunResume"] },
      aborting: { tags: ["Cancelling"] },
      finalized: { tags: ["start"] },
      faulted: { tags: ["start", "Camera position estimation failed"] },
      uploading: { tags: ["importAbort"] },
      editing: { tags: ["Finish the current edit"] },
      busy: { tags: ["another operation"] },
    },
  });
  const active = new Set(["starting", "running", "paused", "aborting"]);
  for (const example of status.cases) {
    const value = example.importing ? "uploading"
      : example.tool === "reconstruction" && active.has(example.state!) ? example.state!
      : active.has(example.state!) ? "busy"
      : example.transaction ? "editing"
      : example.tool === "reconstruction" ? example.state! : "idle";
    const snapshot = operation.resolveState({ value });
    expect(snapshot.hasTag("start"), example.id).toBe(example.start);
    expect([...snapshot.tags].find(tag => tag !== "start") ?? null, example.id).toBe(example.contains);
  }
});

test("a restored window cursor exposes the position for its displayed photo", () => {
  const view = createMachine({
    initial: "gallery",
    states: {
      gallery: { on: { restore: "detail" } },
      detail: { on: { loadPrior: "coordinates" } },
      coordinates: { tags: ["camera position"] },
    },
  });
  const window = createActor(view).start();
  const actual = [window.getSnapshot().hasTag("camera position")];
  window.send({ type: "restore" });
  actual.push(window.getSnapshot().hasTag("camera position"));
  window.send({ type: "loadPrior" });
  actual.push(window.getSnapshot().hasTag("camera position"));
  expect(actual).toEqual(status.restored.trace.map(step => step === "pose-prior"));
  expect(status.restored.axes).toHaveLength(status.restored.position.length);
  window.stop();
});

test("empty and gallery surfaces expose the applicable import or run controls", () => {
  const operation = createMachine({ initial: "idle", states: {
    idle: {}, importing: { tags: ["status"] }, running: { tags: ["status"] }, paused: { tags: ["status"] }, complete: { tags: ["status"] }, finalizing: { tags: ["status"] }, aborting: { tags: ["status"] }, finalized: {}, aborted: {}, faulted: { tags: ["status", "retry"] }, "faulted-editing": { tags: ["status"] },
  } });
  for (const example of status.surfaces) {
    const snapshot = operation.resolveState({ value: example.state });
    expect(snapshot.hasTag("status"), example.id).toBe(example.showStatus);
    expect(example.scope === "sheet" && snapshot.hasTag("retry"), example.id).toBe(example.retry);
    expect(example.scope === "empty" && example.state === "idle", example.id).toBe(example.importStarters);
  }
});
