import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-events-unit/🪞️mirrored-number-and-text-keyboard-laws/submitted-draft.json";
const db = new Database(":memory:");
try {
  for (const row of fixture.cases) {
    const result = db.query("SELECT 'a' || 'b' AS submitted, CASE WHEN ? THEN substr('ab' || ?,1,length('ab' || ?)-1) ELSE 'ab' || ? END AS latest").get(row.backspace, row.afterEnter, row.afterEnter, row.afterEnter) as { submitted: string; latest: string };
    const expected = row.afterEnter === "" ? [result.submitted] : [result.submitted, result.latest];
    if (JSON.stringify(expected) !== JSON.stringify(row.expected)) throw Error(row.id);
  }
  console.log(`${fixture.cases.length} edit cases agree with SQLite`);
} finally { db.close(); }
