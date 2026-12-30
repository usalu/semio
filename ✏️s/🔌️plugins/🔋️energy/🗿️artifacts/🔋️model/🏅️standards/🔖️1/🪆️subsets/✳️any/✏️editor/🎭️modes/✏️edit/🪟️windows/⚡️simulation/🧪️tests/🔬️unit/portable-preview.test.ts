import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { csvParseRows } from "d3-dsv";
import fixture from "./portable-preview.json";

test("the portable climate preview identifies the station only for the exact checkpoint", () => {
    const [location] = csvParseRows(fixture.source);
    expect(location).toHaveLength(10);
    expect(location?.[0]).toBe("LOCATION");
    const [artifact, dialect] = fixture.target.split("!");
    const db = new Database(":memory:");
    try {
        const selected = db.query(`SELECT $name AS name WHERE
            $artifact = $capture AND $dialect = 's.stdio.epw@energyplus/*'
            AND $kind = 'checkpoint' AND $pin = $held`);
        const source = {$artifact: artifact, $capture: artifact, $dialect: dialect, $pin: fixture.pin, $held: fixture.pin, $name: location![1]!};
        const matched = selected.get({...source, $kind: "checkpoint"}) as {name: string};
        expect(fixture.label.en).toBe(`Location: ${matched.name}`);
        expect(fixture.label.de).toBe(`Standort: ${matched.name}`);
        expect(selected.get({...source, $kind: "head"})).toBeNull();
        expect(selected.get({...source, $kind: "checkpoint", $pin: "a-different-checkpoint"})).toBeNull();
    } finally {db.close();}
});
