import { expect, test } from "bun:test";
import {
  bindWorldOverlayProgramsV1, forgetDroppedWorldPickV1, retireWorldOverlaysV1, leftoverWorldArmedWindowIdV1, leftoverWorldSelectionOverlayV1,
  leftoverWorldWindowOverlayV1, publishLeftoverWorldSelectionV1, subscribeLeftoverWorldSelectionV1,
} from "../../🔗️instance-selection/🟦️.ts";
import { spawnedIdOfWindowInstanceV1 } from "../../../🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import law from "./overlay-roots.json";

function shell() {
  const root = {};
  bindWorldOverlayProgramsV1(root, id => spawnedIdOfWindowInstanceV1(id, law.programs));
  return root;
}

const base = { ids: law.picked, hoveredId: null, gumballActive: false, gumballAnchorId: null, activeToolId: law.tool };
const pick = { ...base, hoveredId: law.hovered, activeUtility: law.utilities[0]! };
for (const program of [null, ...law.programs]) test(`keeps shared tools, picks and local hover in ${program ?? "primary"}`, () => {
  const root = shell(), other = shell();
  const name = (id: string) => program ? program + "::" + id : id;
  const front = name(law.windows[0]!), top = name(law.windows[1]!);
  let own = 0, foreign = 0;
  const stop = subscribeLeftoverWorldSelectionV1(() => own++, root, program);
  const stopOther = subscribeLeftoverWorldSelectionV1(() => foreign++, other, program);
  try {
    publishLeftoverWorldSelectionV1(pick, { kind: "window", windowId: front }, root);
    expect(leftoverWorldWindowOverlayV1(front, other)).toBeNull();
    expect(foreign).toBe(0);
    expect(own).toBe(1);
    expect(leftoverWorldArmedWindowIdV1(root, program)).toBe(front);
    expect(leftoverWorldSelectionOverlayV1(root, program)?.ids).toEqual(law.picked);
    expect(leftoverWorldWindowOverlayV1(top, root)).toMatchObject({ ...base, activeUtility: null });
    for (const id of [null, ...law.programs]) if (id !== program) expect(leftoverWorldSelectionOverlayV1(root, id)).toBeNull();
    const stable = leftoverWorldWindowOverlayV1(front, root);
    publishLeftoverWorldSelectionV1({ ...base, activeUtility: law.utilities[1]! }, { kind: "window", windowId: top }, root);
    expect(leftoverWorldWindowOverlayV1(front, root)).toBe(stable);
    publishLeftoverWorldSelectionV1(null, { kind: "window", windowId: top }, root);
    expect(leftoverWorldSelectionOverlayV1(root, program)?.ids).toEqual(law.picked);
    expect(leftoverWorldWindowOverlayV1(front, root)).toBe(stable);
    forgetDroppedWorldPickV1(front, law.picked, [], other);
    expect(leftoverWorldWindowOverlayV1(front, root)).toBe(stable);
    forgetDroppedWorldPickV1(front, law.picked, [], root);
    expect(leftoverWorldWindowOverlayV1(front, root)?.ids).toEqual([]);
    publishLeftoverWorldSelectionV1(pick, { kind: "window", windowId: front }, other);
    retireWorldOverlaysV1(root, program);
    expect(leftoverWorldWindowOverlayV1(front, root)).toBeNull();
    expect(leftoverWorldWindowOverlayV1(front, other)?.ids).toEqual(law.picked);
  } finally { stop(); stopOther(); }
});

test("a separator within a pane name stays under its live program", () => {
  const root = shell();
  const windowId = law.programs[0] + "::" + law.windows[2];
  publishLeftoverWorldSelectionV1(pick, { kind: "window", windowId }, root);
  expect(leftoverWorldSelectionOverlayV1(root, law.programs[0])?.ids).toEqual(law.picked);
});

test("replacing the primary document preserves mounted guest selections", () => {
  const root = shell();
  const program = law.programs[0];
  for (const owner of [null, program]) publishLeftoverWorldSelectionV1(pick, { kind: "document", program: owner }, root);
  retireWorldOverlaysV1(root, null);
  expect(leftoverWorldSelectionOverlayV1(root, null)).toBeNull();
  expect(leftoverWorldSelectionOverlayV1(root, program)?.ids).toEqual(law.picked);
});
