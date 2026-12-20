import { expect, test } from "vitest";
import Ajv from "ajv";
import { board2dVitals } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🔬️board-parsing/🟦️.ts";
import { observedBoardPositions, observedMovedIds, paneFrameChanged, selectionIds } from "../🟦️.ts";
import fixture from "./🔣️.json";

test("only a published empty selection confirms a clear on the board", () => {
  const isSelection = new Ajv().compile({ type: "array", items: { type: "string" } });
  expect(selectionIds(null)).toBeNull();
  expect(selectionIds({ parsed: "false", selection: "[]" })).toBeNull();
  for (const { published, expected } of fixture.selection) {
    let decoded: unknown;
    if (published !== null) {
      try { decoded = JSON.parse(published); } catch { decoded = undefined; }
    }
    expect(isSelection(decoded)).toBe(expected !== null);
    const observed = selectionIds({ parsed: "true", selection: published });
    expect(observed).toEqual(expected);
    expect(observed?.length === 0).toBe(published === "[]");
    expect(observed?.includes("alpha") === false).toBe(published === "[]");
  }
});

test("a stationary verdict requires two valid geometry publications", () => {
  const isPositions = new Ajv().compile({
    type: "object",
    additionalProperties: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 },
  });
  for (const { parsed, count, published, expected } of fixture.position) {
    expect(parsed && isPositions(published) && Object.keys(published ?? {}).length === count).toBe(expected !== null);
    expect(observedBoardPositions(parsed, count, published)).toEqual(expected);
  }
  const hostVitals = board2dVitals(JSON.stringify(fixture.snapshot));
  const stationary = observedBoardPositions(hostVitals.nodes >= 0, hostVitals.nodes, JSON.parse(hostVitals.positionsJson));
  expect(stationary).toEqual({ alpha: [3, 1] });
  expect(observedMovedIds(stationary, stationary)).toEqual([]);
  expect(observedMovedIds(stationary, {})).toEqual(["alpha"]);
  expect(observedMovedIds(stationary, null)).toBeNull();
  expect(observedMovedIds(null, null)).toBeNull();
});

test("a missing screenshot cannot prove a drag preview painted", () => {
  for (const { before, after, changed } of fixture.frames) {
    expect(paneFrameChanged(before, after)).toBe(changed);
  }
});
