import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./birth-credit.json";

test("each birth phase reports the credits its independent SQLite law requires", () => {
    const database = new Database(":memory:");
    try {
        const law = database.query("select case when ?1=2 then 2 else 1 end as items, case when ?1=2 then 2 else 1 end as work");
        for (const row of cases) {
            const expected = law.get(row.turns) as { items: number; work: number };
            expect([row.neededItems, row.neededWork]).toEqual([expected.items, expected.work]);
            expect(row.items < expected.items || row.work < expected.work).toBe(true);
        }
    } finally { database.close(); }
});
