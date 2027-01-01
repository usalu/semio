/** 🧪️ The eased view shift against d3-ease, and which floating things are reported as covering the selection. */
// @vitest-environment jsdom
import { easeCubicOut } from "d3-ease";
import { describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { tidyFlowSelection } from "../../🧹️flow-tidy/🟦️.ts";
import journal from "../../../../🧪️tests/🧫️fixtures/🧫️node-graph-journal/🔣️.json";
import { graphObscuringRects, graphViewShiftCamera } from "../🟦️.ts";

describe("graph view shift", () => {
  it.each(fixture.samples)("is where the eased move puts it after $elapsedMs ms", ({ elapsedMs, camera, done }) => {
    expect(graphViewShiftCamera(fixture.shift.from, fixture.shift.to, elapsedMs)).toEqual({ camera, done });
    const share = easeCubicOut(Math.min(1, elapsedMs / fixture.shift.to.durationMs));
    expect(camera.x).toBeCloseTo(fixture.shift.from.x + (fixture.shift.to.x - fixture.shift.from.x) * share, 9);
  });

  it("reports the panel over the selection and the minimap in container coordinates", () => {
    const { container: [left, top, width, height], selection, panel, minimap, rects } = fixture.obscuring;
    const box = (x: number, y: number, w: number, h: number) => () => ({ left: x, top: y, right: x + w, bottom: y + h, width: w, height: h, x, y }) as DOMRect;
    const host = document.body.appendChild(document.createElement("div"));
    const canvas = host.appendChild(document.createElement("canvas"));
    const floating = document.body.appendChild(document.createElement("div"));
    host.getBoundingClientRect = box(left!, top!, width!, height!);
    floating.getBoundingClientRect = box(panel[0]!, panel[1]!, panel[2]!, panel[3]!);
    document.elementFromPoint = (x, y) => (x >= panel[0]! && y >= panel[1]! ? floating : canvas);
    expect(graphObscuringRects(host, selection, minimap)).toEqual(rects);
  });
});


it("publishes the retained session’s tidy rows to its own graph", async () => {
  const row = journal.answers.find((item) => item.id === "rows-kept-junk-dropped")!;
  const task = { result: Promise.resolve(row.json), subscribe: () => () => {}, cancel: vi.fn() };
  const dispatch = vi.fn(), renderFlow = vi.fn(), paintOverlays = vi.fn();
  const session = { reorganizeSelection: () => task };
  tidyFlowSelection({ sessionRef: { current: session }, scene: { nodes: [], edges: [] }, dispatch, renderFlow, paintOverlays } as never);
  await task.result;
  await Promise.resolve();
  expect(dispatch).toHaveBeenCalledOnce();
  expect(dispatch.mock.calls[0]?.[1]).toEqual({ operations: row.rows });
  expect(renderFlow).toHaveBeenCalledOnce();
  expect(paintOverlays).toHaveBeenCalledOnce();
});


it("does not publish an empty or malformed tidy journal", async () => {
  for (const row of journal.answers.filter((item) => item.rows.length === 0)) {
    const task = { result: Promise.resolve(row.json), subscribe: () => () => {}, cancel: vi.fn() };
    const dispatch = vi.fn(), renderFlow = vi.fn(), paintOverlays = vi.fn();
    tidyFlowSelection({ sessionRef: { current: { reorganizeSelection: () => task } }, dispatch, renderFlow, paintOverlays } as never);
    await task.result;
    await Promise.resolve();
    expect(dispatch).not.toHaveBeenCalled();
    expect(renderFlow).toHaveBeenCalledOnce();
    expect(paintOverlays).toHaveBeenCalledOnce();
  }
});

it("does not publish an answer from a replaced session", async () => {
  let finish!: (value: string) => void;
  const task = { result: new Promise<string>((resolve) => { finish = resolve; }), subscribe: () => () => {}, cancel: vi.fn() };
  const dispatch = vi.fn(), renderFlow = vi.fn(), paintOverlays = vi.fn();
  const sessionRef = { current: { reorganizeSelection: () => task } as object | null };
  tidyFlowSelection({ sessionRef, dispatch, renderFlow, paintOverlays } as never);
  sessionRef.current = null;
  finish(journal.answers[3]!.json);
  await task.result;
  await Promise.resolve();
  expect(dispatch).not.toHaveBeenCalled();
  expect(renderFlow).not.toHaveBeenCalled();
  expect(paintOverlays).not.toHaveBeenCalled();
});

it("keeps consecutive tidy events rather than cancelling the first", async () => {
  const tasks = [0, 1].map(() => ({ result: Promise.resolve(journal.answers[3]!.json), subscribe: () => () => {}, cancel: vi.fn() }));
  const session = { reorganizeSelection: vi.fn().mockReturnValueOnce(tasks[0]).mockReturnValueOnce(tasks[1]) };
  const dispatch = vi.fn(), renderFlow = vi.fn(), paintOverlays = vi.fn();
  const core = { sessionRef: { current: session }, dispatch, renderFlow, paintOverlays };
  tidyFlowSelection(core as never);
  tidyFlowSelection(core as never);
  await Promise.all(tasks.map((task) => task.result));
  await Promise.resolve();
  expect(tasks[0]!.cancel).not.toHaveBeenCalled();
  expect(dispatch).toHaveBeenCalledTimes(2);
});


it("publishes annotation follow rows in the same tidy edit", async () => {
  const task = { result: Promise.resolve(JSON.stringify({ operations: [{ operation: "move", nodeIds: ["n"], dx: 100, dy: 0 }] })), subscribe: () => () => {}, cancel: vi.fn() };
  const dispatch = vi.fn(), renderFlow = vi.fn(), paintOverlays = vi.fn();
  const scene = { nodes: [{ id: "n", x: 0, y: 0, width: 40, height: 40 }], capabilitiesJson: JSON.stringify({ annotations: [{ id: "c", kind: "canvasComment", x: -30, y: -100, width: 60, height: 40, text: "note", color: "blue" }] }) };
  tidyFlowSelection({ sessionRef: { current: { reorganizeSelection: () => task } }, scene, dispatch, renderFlow, paintOverlays } as never);
  await task.result; await Promise.resolve();
  expect(dispatch).toHaveBeenCalledOnce();
  expect(dispatch.mock.calls[0]![1].operations).toEqual([{ operation: "move", nodeIds: ["n"], dx: 100, dy: 0 }, expect.objectContaining({ operation: "move", nodeIds: ["c"], dx: 100, dy: 0 })]);
});
