import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./portable-selection.json";

test("the selected address controls inclusion of the personal weather file", () => {
    const database = new Database(":memory:");
    try {
        const transition = database.query(`SELECT
            CASE WHEN $requested IS $current THEN NULL ELSE 'set-portable-weather' END AS event,
            $requested IS $current AS keepsCapture`);
        for (const row of fixture.cases) {
            const requested = row.value === "same" ? fixture.address
                : row.value === "alternative" ? fixture.alternative : null;
            expect(transition.get({$requested: requested, $current: fixture.address})).toEqual({
                event: row.event,
                keepsCapture: Number(row.keepsCapture),
            });
        }
    } finally { database.close(); }
});
