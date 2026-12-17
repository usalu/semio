import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️mounted-roster.json";

test("mounted raster fixture preserves authored rows and an escaped token", () => {
    const db = new Database(":memory:");
    try {
        const rows = db.query("select json_extract(value, \"$[0]\") as key, json_extract(value, \"$[1]\") as uri from json_each(?1) order by cast(json_each.key as integer)").all(fixture.wire) as {key:string;uri:string}[];
        expect(rows.map(row => [row.key,row.uri])).toEqual(fixture.rows);
        expect(new Set(rows.map(row => row.key)).size).toBe(rows.length);
        expect(fixture.wire).toContain("\\/");
        expect(fixture.replacement).toBe(fixture.wire);
    } finally { db.close(); }
});
