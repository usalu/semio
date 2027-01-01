import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");
const review = JSON.parse(readFileSync(join(root, "bim-bulge-progressive-flatten-review.json"), "utf8"));
const fixtures = JSON.parse(readFileSync(join(objectDir, review.changes.find((row: { path: string }) => row.path.endsWith("flatten-progress.json")).after), "utf8"));

test("progressive chord fixtures match independent SQLite circle sampling", () => {
    const db = new Database(":memory:");
    try {
        const sample = db.query(`
            WITH candidate AS (
                SELECT CASE WHEN ?1 = 0 THEN 1 ELSE
                    MIN(65536, MAX(1, CAST(ceil(abs(?2) /
                        MAX(1e-6, 2 * acos(1 - MIN(1, MAX(1e-12, ?3 / ?1))))) AS INTEGER)))
                    END AS segments
            ), at_angle AS (SELECT segments, ?2 * ?4 / segments AS angle FROM candidate)
            SELECT segments, CASE WHEN ?4 = segments THEN ?5 ELSE ?1 * cos(angle) END AS x,
                CASE WHEN ?4 = segments THEN ?6 ELSE ?1 * sin(angle) END AS y
            FROM at_angle
        `);
        for (const candidate of fixtures.cases) {
            for (const [at, expectedX, expectedY] of candidate.probes) {
                const actual = sample.get(candidate.radius, candidate.sweep, candidate.tolerance, at, ...candidate.end) as { segments: number; x: number; y: number };
                expect(actual.segments).toBe(candidate.count);
                const tolerance = 1e-12 * (1 + candidate.radius);
                expect(Math.abs(actual.x - expectedX)).toBeLessThan(tolerance);
                expect(Math.abs(actual.y - expectedY)).toBeLessThan(tolerance);
            }
        }
    } finally { db.close(); }
});

test("resumable tessellation source and native regression are exact", async () => {
    const bytes = readFileSync(join(root, "bim-bulge-progressive-flatten-review.json"));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe("6ae630a2afd7b4a08538ca82db9b5d067bf3f8c08a1dbb2e4d5373bdca888202");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const row of review.changes) {
        const object = readFileSync(join(objectDir, row.after));
        expect(Bun.SHA256.hash(object, "hex")).toBe(row.after);
        if (row.path.endsWith(".rs")) expect(parser.parse(object.toString()).rootNode.hasError()).toBe(false);
    }
});
