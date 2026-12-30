/** 🧫️ Window utility choices follow shared vectors and independent SQLite selection. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./🔣️.json";
import pendingCases from "./pending.json";
import { resolveWindowUtilityV1, windowUtilityPendingV1 } from "../window-utility.ts";

test("owned utility and explicit clears take precedence only for their surface", () => {
  using db = new Database(":memory:");
  const query = db.query("select case when ?1 != ?2 or ?3 = 0 then ?4 else coalesce(?5, ?6) end as value");
  for (const row of cases) {
    const present = Object.hasOwn(row, "utility");
    const actual = resolveWindowUtilityV1({ surfaceId: row.owner, utilityId: row.utility }, row.surface, row.scene, "select");
    const reference = query.get(row.surface, row.owner, Number(present), row.scene, row.utility ?? null, "select") as { value: string };
    expect(actual).toBe(row.expected);
    expect(actual).toBe(reference.value);
  }
});

test("gestures wait only for the register that can decide them", () => {
  using db = new Database(":memory:");
  const query = db.query("select ?1 or (?2 and nullif(case when ?3 = 0 then coalesce(?4, ?5) else ?4 end, '') is null) as pending");
  for (const row of pendingCases) {
    const readTool = () => ({ value: "draw", generation: 1, revision: 1, pending: row.toolPending });
    const read = () => ({ value: row.live, generation: row.generation, revision: 1, pending: row.windowPending });
    const register = { surfaceId: "pane", utilityId: row.utility, read, readTool };
    const reference = query.get(Number(row.windowPending), Number(row.toolPending), row.generation, row.live, row.utility) as { pending: number };
    expect(windowUtilityPendingV1(register)).toBe(row.pending);
    expect(Boolean(reference.pending)).toBe(row.pending);
    if (!row.generation) expect(windowUtilityPendingV1({ ...register, read: undefined })).toBe(row.pending);
  }
});
