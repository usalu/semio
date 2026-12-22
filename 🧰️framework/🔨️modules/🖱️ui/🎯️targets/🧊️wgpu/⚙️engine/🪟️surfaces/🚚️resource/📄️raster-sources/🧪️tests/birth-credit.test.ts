import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./birth-credit.json";

test("each birth phase reports the credits its independent SQLite law requires", () => {
    const database = new Database(":memory:");
    try {
        const law = database.query("select 1 as items, case when ?1=0 then ?2+1 else 1 end as work");
        for (const row of cases) {
            for (const slotBytes of [1, 128, 4096]) {
                const expected = law.get(row.turns, slotBytes) as { items: number; work: number };
                const fixtureWork = row.neededWork === "slot-bytes-plus-one" ? slotBytes + 1 : row.neededWork;
                expect([row.neededItems, fixtureWork]).toEqual([expected.items, expected.work]);
                expect(row.items < expected.items || row.work < expected.work).toBe(true);
            }
        }
    } finally { database.close(); }
});
