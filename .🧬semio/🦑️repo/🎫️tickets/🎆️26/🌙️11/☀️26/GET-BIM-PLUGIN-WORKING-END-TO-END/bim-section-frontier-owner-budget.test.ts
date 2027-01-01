import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");
const review = JSON.parse(readFileSync(join(root, "bim-section-outline-frontier-owner-review.json"), "utf8"));
const owner = readFileSync(join(objectDir, review.changes.find((row: { path: string }) => row.path.includes("/🧵️gestures/")).after), "utf8");
const factory = readFileSync(join(objectDir, review.changes.find((row: { path: string }) => row.path.includes("io-and-retained-commands")).after), "utf8");

test("Section key copy quantum stays below the dedicated tool turn ceiling", () => {
    const quantum = Number(owner.match(/OUTLINE_KEY_BODY_BYTES: usize = (\d+)/)?.[1]);
    const maximum = Number(owner.match(/SECTION_OUTLINE_TURN_WORK: u64 = (\d+)/)?.[1]);
    expect(quantum).toBe(256);
    expect(maximum).toBe(1024);
    expect(factory).toContain("::gestures::SECTION_OUTLINE_TURN_WORK, 262_144");
    const db = new Database(":memory:");
    try {
        const split = db.query(`
            WITH RECURSIVE split(at, packed, page) AS (
                SELECT 0, 0, 0
                UNION ALL
                SELECT at+1,
                    CASE WHEN packed + length(CAST(substr(?1, at+1, 1) AS blob)) > ?2
                         THEN length(CAST(substr(?1, at+1, 1) AS blob))
                         ELSE packed + length(CAST(substr(?1, at+1, 1) AS blob)) END,
                    page + (packed = 0 OR packed + length(CAST(substr(?1, at+1, 1) AS blob)) > ?2)
                FROM split WHERE at < length(?1)
            )
            SELECT MAX(page) AS turns, MAX(packed) AS maximum FROM split
        `);
        const identifiers = ["a".repeat(4096), "α".repeat(819), "🧱".repeat(409), "a".repeat(255) + "🧱" + "b".repeat(40)];
        expect(identifiers.map(id => split.get(id, quantum))).toEqual([
            { turns: 16, maximum: 256 }, { turns: 7, maximum: 256 },
            { turns: 7, maximum: 256 }, { turns: 2, maximum: 255 },
        ]);
        expect(quantum + 1).toBeLessThan(maximum);
    } finally { db.close(); }
});

test("Section paid frontier owner and factory postimages are exact and parse", async () => {
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const row of review.changes) {
        const source = readFileSync(join(objectDir, row.after));
        expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
        expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);
    }
});
