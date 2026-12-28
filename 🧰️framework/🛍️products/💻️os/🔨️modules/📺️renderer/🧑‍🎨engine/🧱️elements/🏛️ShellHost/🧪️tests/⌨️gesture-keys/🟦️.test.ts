/** ⌨️ The gesture key table, checked against a decision table SQLite evaluates on its own. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { createGestureTapV1, cycleWindowV1, canvasKeepsEscapeV1, drawingSurfaceWindowV1, gestureInputWindowV1, windowGestureRunningV1, registerGestureProbeV1, resolveGestureKeyV1 } from "../../⌨️gesture-keys/🟦️.ts";
import rows from "../🧫️fixtures/⌨️gesture-keys/🔣️.json";
import inputs from "../🧫️fixtures/⌨️gesture-keys/input-window.json";

import owners from "../🧫️fixtures/⌨️gesture-keys/owners.json";

test("duplicate window names keep running gestures and cycle targets in their own shell", () => {
  const shells = new Map(owners.map(row => [row.shell, {}]));
  const remove = owners.map(row => registerGestureProbeV1(row.window, () => row, shells.get(row.shell)!));
  const query = new Database(":memory:").query("SELECT value FROM json_each(?1) WHERE json_extract(value,'$.shell')=?2 AND json_extract(value,'$.window')=?3");
  try {
    for (const { shell, window } of owners) {
      const root = shells.get(shell)!;
      const { value } = query.get(JSON.stringify(owners), shell, window) as { value: string };
      expect({ shell, window, running: windowGestureRunningV1(window, root), cycle: cycleWindowV1(window, root) }).toEqual(JSON.parse(value));
    }
    remove[0]!();
    expect(windowGestureRunningV1("plan", shells.get("left")!)).toBe(false);
    expect(cycleWindowV1("plan", shells.get("right")!)).toBe(true);
    expect(cycleWindowV1("plan", {})).toBe(false);
  } finally {
    remove.forEach(dispose => dispose());
  }
});

test("Space releases once in the original mounted shell and window", () => {
  const tap = createGestureTapV1();
  let calls = 0;
  const [first] = owners;
  for (const owner of owners) {
    tap.hold(first!.window, "drawing", () => { calls++; });
    expect(tap.release(owner.shell === first!.shell, owner.window, "drawing")).toBe(owner === first);
    expect(tap.release(true, first!.window, "drawing")).toBe(false);
  }
  tap.hold(first!.window, "drawing", () => { calls++; });
  expect(tap.release(true, first!.window, "table")).toBe(false);
  tap.hold(first!.window, "drawing", () => { calls++; });
  tap.cancel();
  expect(tap.release(true, first!.window, "drawing")).toBe(false);
  expect(calls).toBe(1);
});

const vote = new Database(":memory:").query(`
  WITH s AS (SELECT
    json_extract(?1,'$.key') AS key, json_extract(?1,'$.modified') AS modified, json_extract(?1,'$.running') AS running,
    json_extract(?1,'$.utility') AS utility, json_extract(?1,'$.editable') AS editable, json_extract(?1,'$.entry') AS entry,
    json_extract(?1,'$.bound') AS bound, json_extract(?1,'$.declaresEscape') AS esc, json_extract(?1,'$.declaresBack') AS back,
    json_extract(?1,'$.surface') AS surface, json_extract(?1,'$.cycle') AS cycle,
    json_extract(?1,'$.previous') AS previous)
  SELECT CASE
    WHEN editable AND entry AND key='Tab' AND (running OR cycle) AND modified AND running AND previous THEN 'dispatch:gesturePrevious'
    WHEN editable AND entry AND key='Tab' AND (running OR cycle) AND NOT modified AND bound IS NOT NULL THEN 'dispatch:' || bound
    WHEN editable AND NOT (running AND entry AND key='Escape') THEN 'native'
    WHEN running AND NOT modified AND length(key)=1 AND instr('0123456789.,-', key) > 0 THEN 'native'
    WHEN key='Escape' AND NOT modified AND (esc OR bound IS NOT NULL) AND running THEN 'dispatch:' || iif(esc, 'canvasEscape', bound)
    WHEN key='Escape' AND NOT modified AND (esc OR bound IS NOT NULL) AND utility NOT IN ('','select') THEN 'cancel-then-disarm:' || iif(esc, 'canvasEscape', bound)
    WHEN key='Escape' AND NOT modified AND (esc OR bound IS NOT NULL) AND cycle THEN 'dispatch:' || iif(esc, 'canvasEscape', bound)
    WHEN key='Backspace' AND running AND NOT modified AND back THEN 'dispatch:gestureBack'
    WHEN key IN ('Backspace','Delete') AND running AND NOT modified THEN 'swallow'
    WHEN key='Tab' AND surface AND modified THEN 'native'
    WHEN key='Tab' AND surface AND cycle AND bound IS NOT NULL THEN 'dispatch:' || bound
    WHEN key='Tab' AND bound IS NOT NULL THEN 'native'
    WHEN key=' ' AND NOT modified AND bound IS NOT NULL THEN 'tap:' || bound
    ELSE 'continue' END AS decision FROM s
`);

for (const row of rows) test(row.name, () => {
  const { decision } = vote.get(JSON.stringify(row.state)) as { decision: string };
  const [kind, actionId] = decision.split(":");
  expect(row.expected).toEqual((actionId ? { kind, actionId } : { kind }) as typeof row.expected);
  expect(resolveGestureKeyV1(row.state)).toEqual(row.expected as never);
});

test("each window answers for its own canvas", () => {
  const shell = {};
  let held = { running: false, cycle: false };
  const remove = registerGestureProbeV1("plan", () => held, shell);
  expect(windowGestureRunningV1("plan", shell)).toBe(false);
  held = { running: true, cycle: false };
  expect(windowGestureRunningV1("world", shell)).toBe(false);
  expect(windowGestureRunningV1(null, shell)).toBe(false);
  expect(windowGestureRunningV1("plan", shell)).toBe(true);
  expect(cycleWindowV1("plan", shell)).toBe(false);
  held = { running: false, cycle: true };
  expect(cycleWindowV1("plan", shell)).toBe(true);
  expect(cycleWindowV1("world", shell)).toBe(false);
  remove();
  expect(cycleWindowV1("plan", shell)).toBe(false);
  expect(drawingSurfaceWindowV1(null)).toBeNull();
});

test("keeps Escape on a canvas that runs a gesture or holds an armed tool", () => {
  expect(canvasKeepsEscapeV1({ running: true, surface: false, utility: "" })).toBe(true);
  expect(canvasKeepsEscapeV1({ running: false, surface: true, utility: "wall" })).toBe(true);
  expect(canvasKeepsEscapeV1({ running: false, surface: true, utility: "select" })).toBe(false);
  expect(canvasKeepsEscapeV1({ running: false, surface: false, utility: "wall" })).toBe(false);
});

test("gesture input uses the addressed mounted canvas", () => {
  const oracle = new Database(":memory:");
  try {
    const expected = oracle.query(`SELECT key.id FROM (
      SELECT coalesce(json_extract(?1,'$.entry'),json_extract(?1,'$.surface'),json_extract(?1,'$.focused')) AS id
    ) AS key JOIN json_each(?1,'$.mounted') AS mounted ON mounted.value=key.id`);
    for (const input of inputs) {
      expect((expected.get(JSON.stringify(input)) as { id: string } | null)?.id ?? null,input.name).toBe(input.expected);
      expect(gestureInputWindowV1(input.mounted,input.focused,input.entry,input.surface),input.name).toBe(input.expected);
    }
  } finally { oracle.close(); }
});
