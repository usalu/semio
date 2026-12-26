/** 📡️ No DOM: jsdom's URL cannot resolve the declaration projection's file URLs.
 * @vitest-environment node
 */
import { flowBrowserDeclaration } from "../../../../../../🌊️flow/🕸️wasm/🌐️browser/📝️declaration/📤️projection/🟦️.ts";
import { expect, it } from "vitest";
import fixture from "../../../../../../🌊️flow/🖥️host/🧪️tests/🧫️fixtures/⏱️cold-preview/📡️transport.json";
import { cancelFlowTasks, syncFlowSessionFromScene } from "../../🔄️flow-session-sync/🟦️.ts";

it("waits for the matching snapshot and operator table and retries refused evaluation", async () => {
  const pending: Array<(value: unknown) => void> = [];
  const calls: string[] = [];
  const task = (name: string, delayed = false) => {
    calls.push(name);
    let resolve!: (value: unknown) => void;
    const result = new Promise<unknown>(done => { resolve = done; });
    if (delayed) pending.push(resolve); else resolve(true);
    return { result, subscribe: () => () => {}, cancel: () => {} };
  };
  let accepts = fixture.cases.find(row => row.id === "changed-scene")!.accepted;
  const session = {
    synchronizeSnapshotJson: () => task("snapshot", true),
    setMarksJson: () => task("marks"),
    setNeuronKindInfosJson: () => task("operators", true),
    applyEvalOutputsJson: () => { calls.push("eval"); return { result: Promise.resolve(accepts), subscribe: () => () => {}, cancel: () => {} }; },
    setNodeStatuses: () => task("status"),
  } as unknown as Parameters<typeof syncFlowSessionFromScene>[0];
  const scene = { hostSnapshotJson: "scene", evalJson: "eval", statusJson: "status", operators: [{ id: "operator" }] } as unknown as Parameters<typeof syncFlowSessionFromScene>[1];
  syncFlowSessionFromScene(session, scene, {});
  await new Promise(resolve => setTimeout(resolve, 40));
  expect(calls).not.toContain("eval");
  for (const resolve of pending.splice(0)) resolve(true);
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(calls.filter(call => call === "eval")).toHaveLength(1);
  accepts = fixture.cases.find(row => row.id === "same-scene")!.accepted;
  syncFlowSessionFromScene(session, scene, {});
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(calls.filter(call => call === "eval")).toHaveLength(2);
  cancelFlowTasks(session);
});

it("cancels a superseded evaluation and ignores its late completion", async () => {
  const pending: Array<(value: unknown) => void> = [];
  let cancelled = 0;
  let statuses = 0;
  const ready = () => ({ result: Promise.resolve(true), subscribe: () => () => {}, cancel: () => {} });
  const session = {
    synchronizeSnapshotJson: ready,
    setMarksJson: ready,
    applyEvalOutputsJson: () => {
      let resolve!: (value: unknown) => void;
      const result = new Promise<unknown>(done => { resolve = done; });
      pending.push(resolve);
      return { result, subscribe: () => () => {}, cancel: () => { cancelled++; } };
    },
    setNodeStatuses: () => { statuses++; return ready(); },
  } as unknown as Parameters<typeof syncFlowSessionFromScene>[0];
  const scene = { hostSnapshotJson: "first", evalJson: "first", statusJson: "status" } as unknown as Parameters<typeof syncFlowSessionFromScene>[1];
  syncFlowSessionFromScene(session, scene, {});
  await new Promise(resolve => setTimeout(resolve, 0));
  syncFlowSessionFromScene(session, { ...scene, hostSnapshotJson: "second", evalJson: "second" }, {});
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(cancelled).toBeGreaterThan(0);
  expect(pending).toHaveLength(2);
  const before = statuses;
  pending[0]!(true);
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(statuses).toBe(before);
  pending[1]!(true);
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(statuses).toBe(before + 1);
  cancelFlowTasks(session);
});

it("does not apply an obsolete evaluation after a scene removes it", async () => {
  let resolve!: (value: unknown) => void;
  let applied = 0;
  const session = {
    synchronizeSnapshotJson: () => ({ result: new Promise(done => { resolve = done; }), subscribe: () => () => {}, cancel: () => {} }),
    setMarksJson: () => ({ result: Promise.resolve(), subscribe: () => () => {}, cancel: () => {} }),
    applyEvalOutputsJson: () => { applied++; throw Error("unexpected evaluation"); },
  } as unknown as Parameters<typeof syncFlowSessionFromScene>[0];
  const scene = { hostSnapshotJson: "scene", evalJson: "old" } as unknown as Parameters<typeof syncFlowSessionFromScene>[1];
  syncFlowSessionFromScene(session, scene, {});
  syncFlowSessionFromScene(session, { ...scene, evalJson: undefined }, {});
  resolve(true);
  await new Promise(done => setTimeout(done, 0));
  expect(applied).toBe(0);
  cancelFlowTasks(session);
});

it("projects the ABI evaluation result on both browser surfaces", () => {
  const declaration = flowBrowserDeclaration();
  expect(declaration).toContain("applyEvalOutputsJson(json: string): FlowTask<boolean>");
  expect(declaration.match(/applyEvalOutputsJson\(args: \{ readonly json: string \}\): FlowTask<boolean>/g)).toHaveLength(2);
  expect(declaration).toContain("previewText(): FlowTask<unknown>");
});
