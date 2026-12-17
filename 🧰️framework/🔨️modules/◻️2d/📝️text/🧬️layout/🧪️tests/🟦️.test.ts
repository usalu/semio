import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { decodeDrawingTextLayout, encodeDrawingTextLayout } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import corpus from "../../../../../🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json";

test("drawing text layout has the same wire values as the shared SQLite corpus", () => {
    const database = new Database(":memory:");
    try {
        const layout = database.query(`
            select json_object(
                'content', json_extract(?1, '$.content'),
                'family', json_extract(?1, '$.family'),
                'x', json_extract(?1, '$.x'),
                'y', json_extract(?1, '$.y'),
                'size', json_extract(?1, '$.size'),
                'transform', json(json_extract(?1, '$.transform'))
            ) as wire
            where json_extract(?1, '$.family') in (select value from json_each(?2))
                and json_extract(?1, '$.size') > 0
                and json_array_length(?1, '$.transform') = 6
        `);
        for (const value of corpus.cases) {
            const row = layout.get(JSON.stringify(value), JSON.stringify(schema.properties.family.enum)) as { wire: string } | null;
            expect(row).not.toBeNull();
            expect(encodeDrawingTextLayout(decodeDrawingTextLayout(value))).toEqual(JSON.parse(row!.wire));
        }
    } finally {
        database.close();
    }
});

test("drawing text layout rejects values outside its authored shape", () => {
    const valid = corpus.cases[0]!;
    for (const invalid of [
        null,
        { ...valid, family: "unknown" },
        { ...valid, x: Infinity },
        { ...valid, size: 0 },
        { ...valid, transform: [1, 0, 0, 1, 0] },
        { ...valid, transform: [1, 0, 0, 1, 0, NaN] },
        { ...valid, extra: true },
    ]) expect(() => decodeDrawingTextLayout(invalid)).toThrow();
});
