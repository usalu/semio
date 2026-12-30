import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { requireNormsReleasePlanV1 } from "../🔧️producer/📋️plan.ts";
import fixture from "./🧫️release-plan.json" with { type: "json" };

test("the release plan contains each authored component at its exact manifest", () => {
  const db = new Database(":memory:");
  try {
    const difference = db.query(`select
      (select count(*) from json_each(?1)) = (select count(*) from json_each(?2))
      and not exists(select value from json_each(?1) except select value from json_each(?2))
      and not exists(select value from json_each(?2) except select value from json_each(?1)) as accepted`);
    for (const row of fixture.cases) {
      const members = row.members.map((index, member) => ({ ...fixture.owners[index]!, ...(row.replaceManifest && member === 0 ? { manifest: row.replaceManifest } : {}) }));
      const oracle = difference.get(JSON.stringify(fixture.owners), JSON.stringify(members)) as { accepted: number };
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
      const check = () => requireNormsReleasePlanV1(fixture.owners, members);
      if (row.accepted) expect(check).not.toThrow();
      else expect(check).toThrow("exactly the declared Norms components");
    }
  } finally { db.close(); }
});
