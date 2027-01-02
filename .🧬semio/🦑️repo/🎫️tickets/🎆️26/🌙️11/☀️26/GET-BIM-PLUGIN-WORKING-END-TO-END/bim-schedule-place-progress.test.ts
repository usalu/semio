import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const vectors = await Bun.file(import.meta.dir + "/bim-schedule-place-progress.vectors.json").json();
const product = Bun.env.SEMIO_BIM_SCHEDULE_PLACE_VIEWPORT;
if (product) test("Schedule Place no longer draws a fixed table height", async () => {
    const source = await Bun.file(product).text();
    expect(source).not.toContain("10.0 * table.text_size");
    expect(source).toContain("SchedulePlaceProgress::Ready");
});

test("Schedule placement preview states match the SQLite authority oracle", () => {
    const db = new Database(":memory:");
    try {
        const query = db.query(`
            WITH input(row, sheet, schedule, revision) AS (VALUES (?1, ?2, ?3, ?4)),
            candidate AS (
                SELECT json_extract(row, '$.phase') AS phase,
                       json_extract(row, '$.bounds') AS bounds,
                       json_extract(row, '$.completed') AS done,
                       json_extract(row, '$.total') AS total
                FROM input
                WHERE json_extract(row, '$.scope[0]') = sheet
                  AND json_extract(row, '$.scope[1]') = schedule
                  AND json_extract(row, '$.scope[2]') = revision
            )
            SELECT CASE
                WHEN phase = 'ready' AND json_extract(bounds, '$[0]') > 0
                    AND json_extract(bounds, '$[1]') > 0 THEN json_array('ready', json(bounds))
                WHEN phase = 'unavailable' THEN json_array('unavailable', null)
                WHEN phase = 'preparing' AND ((total > 0 AND done BETWEEN 0 AND total) OR (total = 0 AND done > 0))
                    THEN json_array('preparing', json_array(done, total))
                ELSE json_array('preparing', null)
            END AS state FROM candidate
            UNION ALL SELECT json_array('preparing', null) WHERE NOT EXISTS (SELECT 1 FROM candidate)
        `);
        for (const row of vectors.cases) {
            const result = query.get(JSON.stringify(row.prepared), ...vectors.scope) as { state: string };
            expect(JSON.parse(result.state), row.name).toEqual(row.expected);
        }
    } finally {
        db.close();
    }
});
