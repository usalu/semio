import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");

test("visible page selection retains exact row positions and ignores duplicate or off-page IDs", () => {
    const page = Array.from({ length: 64 }, (_, i) => "id-" + String(i).padStart(2, "0"));
    const cases = [
        { selection: ["id-63", "outside", "id-04", "id-63"], expected: [4, 63] },
        { selection: [], expected: [] },
        { selection: [...page].reverse().concat("outside"), expected: page.map((_, i) => i) },
    ];
    const db = new Database(":memory:");
    try {
        const query = db.query(`
            WITH rows AS (SELECT CAST(key AS INTEGER) AS position, value AS id FROM json_each(?))
            SELECT position FROM rows
            WHERE EXISTS (SELECT 1 FROM json_each(?) AS picked WHERE picked.value = rows.id)
            ORDER BY position
        `);
        for (const { selection, expected } of cases) {
            expect(query.all(JSON.stringify(page), JSON.stringify(selection))).toEqual(expected.map(position => ({ position })));
        }
    } finally { db.close(); }
});

test("borrowed render selection and fixed-width page membership are exact Rust postimages", async () => {
    const review = readFileSync(join(root, "bim-outline-selection-render-review.json"));
    expect(Bun.SHA256.hash(review, "hex")).toBe("e4c54f3ad5c5d8b53a1f55660b29b1b6de6a697e8c23cf3afcdef4395802581b");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const row of JSON.parse(review.toString()).changes) {
        const source = readFileSync(join(objectDir, row.after));
        expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
        expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);
    }
});
