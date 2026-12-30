import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import spec from "./renderer-command-drafts.json" with { type: "json" };

const { switchCommandDraftsV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/📝️command-drafts/🟦️.ts"));
test("Architect command drafts stay inside the document that owns them", () => {
  const oracle = new Database(":memory:");
  try {
    let state: ReturnType<typeof switchCommandDraftsV1> = spec.initial;
    for (const step of spec.steps) {
      const expectedInactive = oracle.query(`select key from json_each(?1)
        where key != ?2 and key in (select value from json_each(?3))
        union
        select ?4 where ?4 != ?2 and ?4 in (select value from json_each(?3))
        and exists(select 1 from json_each(?5) where key not like 'os:%')
        order by key`).all(JSON.stringify(state.inactive ?? {}), step.to, JSON.stringify(step.open),
        step.from, JSON.stringify(state.stagedArgsByCommandId)).map(row => (row as { key: string }).key);
      expect(expectedInactive).toEqual(step.liveDrafts);
      state = switchCommandDraftsV1(state, step.from, step.to, new Set(step.open));
      expect(Object.keys(state.inactive ?? {}).sort()).toEqual(step.liveDrafts);
      expect(Object.keys(state.stagedArgsByCommandId).sort()).toEqual(step.commands);
      expect(state.expandedCommandId).toBe(step.active);
      expect(state.stagedArgsByCommandId["os:share"]).toEqual({ mode: "viewer" });
    }
  } finally { oracle.close(); }
});
