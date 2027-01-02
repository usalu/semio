import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./bim-successor-product-compose.vectors.json";
import { composeBimProductRowV1, type ProductRow } from "./bim-successor-product-compose.ts";

test("a successor product review composes exact staged transitions", () => {
    using db = new Database(":memory:");
    const oracle = db.query(`
        WITH row(selected, draft) AS (VALUES (?1, ?2)), value AS (
            SELECT selected, draft,
                   json_extract(selected, '$.stage') AS owner,
                   json_extract(selected, '$.before') AS base,
                   json_extract(selected, '$.after') AS intermediate,
                   json_extract(draft, '$.after') AS latest FROM row
        )
        SELECT CASE
            WHEN selected = 'null' THEN draft
            WHEN draft = 'null' THEN selected
            WHEN owner IS NOT json_extract(draft, '$.stage') OR
                 intermediate IS NOT json_extract(draft, '$.before') THEN json_quote('refused')
            WHEN base IS latest THEN 'null'
            ELSE json_object('stage', owner, 'before', base, 'after', latest)
        END AS result FROM value
    `);
    const row = (value: unknown) => value === null ? undefined :
        { ...value as ProductRow, path: "product/file", source: "object" as const };
    for (const vector of vectors) {
        expect(JSON.parse((oracle.get(JSON.stringify(vector.selected), JSON.stringify(vector.draft)) as { result: string }).result), vector.name).toEqual(vector.expected);
        const evaluate = () => composeBimProductRowV1(row(vector.selected), row(vector.draft));
        if (vector.expected === "refused") expect(evaluate, vector.name).toThrow();
        else expect(evaluate(), vector.name).toEqual(row(vector.expected));
    }
});
