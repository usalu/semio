import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const root = import.meta.dir + "/🗑️generated";
const vector = await Bun.file(import.meta.dir + "/bim-schedule-printed-cell.vectors.json").json();

test("streamed Schedule cell texts match the canonical numeric and bilingual display vectors", async () => {
    const review = await Bun.file(root + "/bim-schedule-printed-cell-review.json").json();
    const [calculated, schedule] = await Promise.all(review.changes.slice(0, 2).map(async (row: { after: string }) => {
        const bytes = await Bun.file(root + "/schedule-printed-cell-objects/" + row.after).bytes();
        expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
        return new TextDecoder().decode(bytes) as string;
    }));
    expect(calculated).toContain("pub fn write_left_out_to");
    expect(schedule).toContain("cell.write_printed_to(output, |out, language, value|");
    expect(schedule).toContain("None => compact_number_to(out, value)");
    const db = new Database(":memory:");
    try {
        const query = db.query(`
            WITH payload(doc) AS (VALUES (?1)), fields AS (
                SELECT json_extract(doc, '$.kind') kind,
                    json_extract(doc, '$.code') code,
                    json_extract(doc, '$.text') text,
                    json_extract(doc, '$.summed') included,
                    json_extract(doc, '$.leftOut') skipped,
                    rtrim(rtrim(printf('%.6f', json_extract(doc, '$.value')), '0'), '.') rounded
                FROM payload
            ), display AS (
                SELECT *, CASE WHEN rounded IN ('0', '-0', '') THEN '0' ELSE rounded END number,
                    printf('%d %s', skipped, iif(skipped=1,'row left out','rows left out')) en,
                    printf('%d %s', skipped, iif(skipped=1,'Zeile ausgelassen','Zeilen ausgelassen')) de
                FROM fields
            )
            SELECT CASE kind
                WHEN 'empty' THEN ''
                WHEN 'text' THEN text
                WHEN 'number' THEN number
                WHEN 'error' THEN iif(code='total-of-text','Text cannot be summed / Text lässt sich nicht summieren','#' || code)
                WHEN 'partial' THEN iif(included=0,'not summed: '||en||' / nicht summiert: '||de,
                    printf('%s (sum of %d %s; %s) / %s (Summe aus %d %s; %s)',
                        number,included,iif(included=1,'row','rows'),en,number,included,iif(included=1,'Zeile','Zeilen'),de))
            END AS text FROM display
        `);
        for (const row of vector.cases) {
            const result = query.get(JSON.stringify(row)) as { text: string };
            expect(result.text).toBe(row.expected);
        }
    } finally { db.close(); }
});
