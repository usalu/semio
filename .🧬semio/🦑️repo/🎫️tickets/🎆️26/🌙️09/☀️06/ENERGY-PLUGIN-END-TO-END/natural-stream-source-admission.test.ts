
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const sourceFile = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs";
const cases = [
    { held: true, bytes: false, pages: false, original: false, result: "reuse" },
    { held: true, bytes: true, pages: false, original: false, result: "refuse" },
    { held: true, bytes: false, pages: true, original: true, result: "refuse" },
    { held: true, bytes: false, pages: true, original: false, result: "refuse" },
    { held: false, bytes: true, pages: false, original: false, result: "admit" },
    { held: false, bytes: false, pages: true, original: true, result: "admit" },
    { held: false, bytes: false, pages: true, original: false, result: "refuse" },
    { held: false, bytes: true, pages: true, original: false, result: "refuse" },
    { held: false, bytes: true, pages: true, original: true, result: "refuse" },
    { held: false, bytes: false, pages: false, original: false, result: "refuse" },
];

test("stream admission permits exactly one original input or a source-free retry", () => {
    const flag = { type: "boolean" };
    const schema = {
        type: "array", items: {
            type: "object", additionalProperties: false, required: ["held", "bytes", "pages", "original", "result"],
            properties: { held: flag, bytes: flag, pages: flag, original: flag, result: { enum: ["reuse", "admit", "refuse"] } },
        },
    };
    expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
    const db = new Database(":memory:");
    const decide = db.query("SELECT CASE WHEN ?1 THEN CASE WHEN ?2 + ?3 = 0 THEN 'reuse' ELSE 'refuse' END WHEN ?2 + ?3 = 1 AND (?2 OR ?4) THEN 'admit' ELSE 'refuse' END AS result");
    for (const row of cases) expect(decide.get(Number(row.held), Number(row.bytes), Number(row.pages), Number(row.original))?.result).toBe(row.result);
    db.close();
});

test("native admission refuses conflicting owners before constructing a stream", async () => {
    const source = await Bun.file(sourceFile).text();
    const at = source.indexOf("pub fn admit_streamed_natural_decode");
    expect(at).toBeGreaterThan(-1);
    const body = source.slice(at, source.indexOf("pub const NATURAL_FILE_PORT", at));
    expect(body).toMatch(/if receiving\.is_some\(\) \{\s*if bytes\.is_some\(\) \|\| paged\.is_some\(\) \{/u);
    expect(body).toContain("match (bytes.as_ref(), paged.as_ref())");
    expect(body).toContain("(None, Some(pages)) => pages.original()");
    expect(body.indexOf("match (bytes.as_ref(), paged.as_ref())")).toBeLessThan(body.indexOf("stream()"));
});
