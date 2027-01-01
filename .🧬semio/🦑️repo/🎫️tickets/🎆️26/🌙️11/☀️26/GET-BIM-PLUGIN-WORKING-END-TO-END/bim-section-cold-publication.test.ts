import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const fixtures = JSON.parse(readFileSync(join(import.meta.dirname, "bim-section-cold-publication.vectors.json"), "utf8"));

test("the Section work gate requires an exact completed mounted lease", () => {
    const sqlite = new Database(":memory:");
    try {
        const rows = sqlite.query(`
            WITH flags AS (
                SELECT key, value,
                    (json_extract(value, '$.committed') & json_extract(value, '$.inferenceReady')
                     & json_extract(value, '$.healthy') & json_extract(value, '$.hasDrawing')) AS request
                FROM json_each(?)
            )
            SELECT request, (request & json_extract(value, '$.mounted')
                & json_extract(value, '$.leaseMatches') & json_extract(value, '$.complete')) AS publish
            FROM flags ORDER BY CAST(key AS INTEGER)
        `).all(JSON.stringify(fixtures));
        expect(rows).toEqual(fixtures.map((v: { request: boolean; publish: boolean }) => ({ request: Number(v.request), publish: Number(v.publish) })));
    } finally {
        sqlite.close();
    }
});
