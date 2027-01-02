/** 🧹️ What one tidy sends: the session's rows, and the annotations that follow its readable moves.
 * @see ./🔣️.json */
import { expect, it, vi } from "vitest";
import { tidyFlowSelection } from "../🟦️.ts";
import fixture from "./🔣️.json";

const scene = { nodes: [{ id: "n", x: 0, y: 0, width: 40, height: 40 }], capabilitiesJson: JSON.stringify({ annotations: [fixture.note] }) };

async function tidy(rows: readonly object[]) {
  const result = Promise.resolve(JSON.stringify({ operations: rows })), dispatch = vi.fn();
  const core = { sessionRef: { current: { reorganizeSelection: () => ({ result, subscribe: () => () => {}, cancel: vi.fn() }) } }, scene, dispatch, renderFlow: vi.fn(), paintOverlays: vi.fn() };
  tidyFlowSelection(core as never);
  await result;
  await Promise.resolve();
  expect(core.paintOverlays).toHaveBeenCalledOnce();
  return dispatch.mock.calls[0]?.[1].operations as Record<string, unknown>[];
}

it.each(fixture.cases)("$id", async ({ rows, follows }) => {
  const operations = await tidy(rows);
  expect(operations.slice(0, rows.length)).toEqual(rows);
  expect(operations.slice(rows.length).map(({ nodeIds, dx, dy }) => ({ nodeIds, dx, dy }))).toEqual(follows);
});

it("keeps the gesture of its moves and gives two tidies without one different ones", async () => {
  const move = fixture.cases[0]!.rows[0]!, gesture = async (row: object) => (await tidy([row]))[1]!.gestureId;
  expect(await gesture({ ...move, gestureId: "g" })).toBe("g");
  expect(await gesture(move)).not.toBe(await gesture(move));
});


it("does not repaint a session replaced during tidy dispatch", async () => {
  const result = Promise.resolve(JSON.stringify({ operations: fixture.cases[0]!.rows }));
  const session = { reorganizeSelection: () => ({ result, subscribe: () => () => {}, cancel: vi.fn() }) };
  const core = { sessionRef: { current: session as typeof session | null }, scene, dispatch: vi.fn(), renderFlow: vi.fn(), paintOverlays: vi.fn() };
  core.dispatch.mockImplementation(() => { core.sessionRef.current = null; });
  tidyFlowSelection(core as never);
  await result;
  await Promise.resolve();
  expect(core.dispatch).toHaveBeenCalledOnce();
  expect(core.renderFlow).not.toHaveBeenCalled();
  expect(core.paintOverlays).not.toHaveBeenCalled();
});
