import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import fixture from "./bim-outline-document-authority.vectors.json";

test("the staged outline binds the complete rendered document frontier", () => {
    const root = join(import.meta.dirname, "🗑️generated", "outline-document-authority");
    const { changes } = JSON.parse(readFileSync(join(root, "review.json"), "utf8"));
    const files = new Map<string, Buffer>();
    for (const { path, after } of changes) {
        const bytes = readFileSync(join(root, after));
        expect(Bun.SHA256.hash(bytes, "hex")).toBe(after);
        files.set(path.split("/").slice(-2).join("/"), bytes);
    }
    expect(files.get("🌳️canvas-outline/🧫️presentation-authority.json")?.toString()).toBe(
        readFileSync(join(import.meta.dirname, "bim-outline-document-authority.vectors.json"), "utf8"),
    );
    expect(files.get("🌳️outline-page/🦀️.rs")?.toString()).toContain("operation.canonical_base_revision, operation.generation");
    expect(files.get("🖥️play-app/🦀️.rs")?.toString().match(/outline_presentation_anchor\(/gu)).toHaveLength(2);
    using db = new Database(":memory:");
    const query = db.query(`
        WITH supplied(surface, view, tail, generation, epoch, mode) AS (VALUES (?1, ?2, ?3, ?4, ?5, ?6)),
             wire AS (SELECT surface || CASE WHEN mode = 'no-view-separator' THEN '' ELSE ':' || view END
                || ':' || CASE mode WHEN 'omit-revision' THEN '' WHEN 'uppercase-revision'
                    THEN upper(hex(zeroblob(31)) || printf('%02x', tail)) ELSE hex(zeroblob(31)) || printf('%02x', tail) END
                || '@' || CASE mode WHEN 'no-generation' THEN '' WHEN 'short-generation' THEN substr(generation, 2) || '.' ELSE generation || '.' END
                || epoch AS value FROM supplied)
        SELECT value = ?7 || ':' || ?2 || ':' || hex(zeroblob(31)) || printf('%02x', ?8) || '@' || ?9 || '.' || ?10 AS matches FROM wire
    `);
    for (const vector of fixture.cases) {
        expect(query.get(
            vector.surface ?? fixture.surface, fixture.view, vector.revisionTail ?? fixture.revisionTail,
            vector.generation ?? fixture.generation, vector.epoch ?? fixture.epoch, vector.encoding ?? "",
            fixture.surface, fixture.revisionTail, vector.currentGeneration ?? fixture.generation, fixture.epoch,
        ), vector.name).toEqual({ matches: Number(vector.expected) });
    }
});
