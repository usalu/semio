import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "../../🧫️fixtures/dispatcher.json" with { type: "json" };

test("SQLite independently projects the dispatch route and outcome", () => {
    const oracle = new Database(":memory:");
    try {
        const query = oracle.query(`SELECT
            CASE WHEN json_extract(?1, '$.frontExit') IS NULL THEN 'child' ELSE 'front' END AS route,
            coalesce(json_extract(?1, '$.frontExit'), json_extract(?1, '$.childExit')) AS status`);
        for (const row of cases) {
            const actual = query.get(JSON.stringify(row)) as { route: string; status: number | null };
            expect(actual.status === null ? { route: actual.route, error: "interrupted" } : actual).toEqual(row.expected);
        }
    } finally {
        oracle.close();
    }
});
