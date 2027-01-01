import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");

test("one retirement slot keeps original rows during grant denial", () => {
    const sqlite = new Database(":memory:");
    try {
        const operations = [[0, 130], [1, 200], [2, 0], [1, 200], [2, 0]];
        const rows = sqlite.query(`
            WITH RECURSIVE events AS (
                SELECT CAST(key AS INTEGER) AS seq, json_extract(value, '$[0]') AS kind,
                    json_extract(value, '$[1]') AS size FROM json_each(?)
            ), state(seq, resident, released) AS (
                SELECT -1, 0, 0
                UNION ALL
                SELECT e.seq,
                  CASE WHEN e.kind < 2 AND s.resident = 0 THEN e.size
                       WHEN e.kind = 2 AND s.resident > 0 THEN 0
                       ELSE s.resident END,
                  CASE WHEN e.kind = 2 THEN s.released + s.resident ELSE s.released END
                FROM state s JOIN events e ON e.seq = s.seq + 1
            )
            SELECT resident, released FROM state WHERE seq >= 0 ORDER BY seq
        `).all(JSON.stringify(operations));
        expect(rows).toEqual([
            { resident: 130, released: 0 }, { resident: 130, released: 0 },
            { resident: 0, released: 130 }, { resident: 200, released: 130 },
            { resident: 0, released: 330 },
        ]);
    } finally { sqlite.close(); }
});

for (const [layer, pin] of [
    ["row", "c6a777c9b88f069f5512d65e5466efa3cd8f2eb84be3112cea1f54100c8580ed"],
    ["published", "d56dd72c1ec438da9de960b63d066c434fae4bb25cdc027a7adfb55dc629df24"],
]) test(`Section outline ${layer} retirement and owner wiring are exact and parse`, async () => {
    const review = readFileSync(join(root, `bim-section-outline-${layer}-retirement-review.json`));
    expect(Bun.SHA256.hash(review, "hex")).toBe(pin!);
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const row of JSON.parse(review.toString()).changes) {
        const file = readFileSync(join(objectDir, row.after));
        expect(Bun.SHA256.hash(file, "hex")).toBe(row.after);
        expect(parser.parse(file.toString()).rootNode.hasError()).toBe(false);
    }
});
