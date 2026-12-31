import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./cases.json";
import { escapeLeavesUtilityV1, gestureWindowV1, registerGestureProbeV1 } from "../🟦️.ts";

test("gesture selection respects candidate order and live owners", () => {
  const primary = {}, foreign = {};
  const running = () => ({ running: true, cycle: false });
  const a = registerGestureProbeV1("active", running, primary);
  const b = registerGestureProbeV1("second", running, primary);
  const c = registerGestureProbeV1("other", running, foreign);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE gestures(shell TEXT, window_id TEXT)");
    db.run("INSERT INTO gestures VALUES ('primary','active'), ('primary','second'), ('foreign','other')");
    const first = db.query(`
      SELECT candidate.value AS window_id FROM json_each(?1) AS candidate
      JOIN gestures ON gestures.window_id = candidate.value AND gestures.shell = ?2
      ORDER BY candidate.key LIMIT 1
    `);
    for (const row of cases) {
      const oracle = first.get(JSON.stringify(row.candidates), row.shell) as { window_id: string } | null;
      expect(oracle?.window_id ?? null).toBe(row.expected);
      expect(gestureWindowV1(row.candidates, row.shell === "primary" ? primary : foreign)).toBe(row.expected);
    }
    a();
    expect(gestureWindowV1(["active", "second"], primary)).toBe("second");
    b();
    expect(gestureWindowV1(["second"], primary)).toBeNull();
    expect(gestureWindowV1(["second", "other"], foreign)).toBe("other");
  } finally { a(); b(); c(); db.close(); }
});

test("escape leaves an armed utility and hands resting selection to the app", () => {
  expect([undefined, null, "", "select", "drawPoint", "terrainRaise"].map((utility) => escapeLeavesUtilityV1(utility))).toEqual([false, false, false, false, true, true]);
});
