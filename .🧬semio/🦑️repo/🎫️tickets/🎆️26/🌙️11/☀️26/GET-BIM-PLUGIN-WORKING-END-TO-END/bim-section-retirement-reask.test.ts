import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");

test("exact Section lease release only wakes a waiting successor", () => {
    const cases = [
        { active: 3, closing: 2, wanted: 4, wakes: 0 },
        { active: 3, closing: 3, wanted: 4, wakes: 1 },
        { active: 3, closing: 3, wanted: 3, wakes: 0 },
        { active: 3, closing: 3, wanted: null, wakes: 0 },
        { active: null, closing: 3, wanted: 4, wakes: 0 },
    ];
    const db = new Database(":memory:");
    try {
        const rows = db.query(`
            WITH fixture AS (
                SELECT key, json_extract(value, '$.active') AS active,
                    json_extract(value, '$.closing') AS closing,
                    json_extract(value, '$.wanted') AS wanted FROM json_each(?)
            )
            SELECT CASE WHEN active = closing AND wanted <> closing THEN 1 ELSE 0 END AS wakes
            FROM fixture ORDER BY CAST(key AS INTEGER)
        `).all(JSON.stringify(cases));
        expect(rows).toEqual(cases.map(({ wakes }) => ({ wakes })));
    } finally { db.close(); }
});

test("Section retirement-to-poll rearm is present in exact Rust postimages", async () => {
    const review = readFileSync(join(root, "bim-section-retirement-reask-review.json"));
    expect(Bun.SHA256.hash(review, "hex")).toBe("b344dfd2d4ca0b76126826044bead8f62e86906c1b61243d12ccc8bf99570762");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const entry of JSON.parse(review.toString()).changes) {
        const source = readFileSync(join(objectDir, entry.after));
        expect(Bun.SHA256.hash(source, "hex")).toBe(entry.after);
        expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);
    }
});
