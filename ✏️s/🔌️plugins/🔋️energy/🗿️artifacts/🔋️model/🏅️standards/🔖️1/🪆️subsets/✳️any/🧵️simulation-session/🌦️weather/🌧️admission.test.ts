import { expect, test } from "bun:test";
import { csvParseRows } from "d3-dsv";
import cases from "./🌧️admission.json";

const source = await Bun.file(new URL("../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw", import.meta.url)).text();
const lines = source.split(/\r?\n/).slice(0, 10);

test("the full Denver typical year advances one civil hour at a time", () => {
    const records = csvParseRows(source).slice(8).filter((row) => row.length > 1);
    expect(records).toHaveLength(8_760);
    let previous: string[] | undefined;
    for (const row of records) {
        if (previous) {
            const following = new Date(Date.UTC(Number(previous[0]), Number(previous[1]) - 1, Number(previous[2]), Number(previous[3])));
            const expected = [following.getUTCMonth() + 1, following.getUTCDate(), following.getUTCHours() + 1];
            expect(row.slice(1, 4).map(Number)).toEqual(expected);
        }
        previous = row;
    }
});

for (const { name, line, column, value, columns, accept } of cases) {
    test(name, () => {
        const rows = csvParseRows(lines.join("\n"));
        if (line !== null && column !== null && value !== null) rows[line]![column] = value;
        if (line !== null && columns !== undefined) {
            const row = rows[line]!;
            if (columns > row.length) row.push("0");
            else row.length = columns;
        }
        const first = rows[8]!;
        const second = rows[9]!;
        const timestamp = (row: string[]) => Date.UTC(Number(row[0]), Number(row[1]) - 1, Number(row[2]), Number(row[3]) - 1);
        const valid = rows[0]!.slice(6).every((field) => Number.isFinite(Number(field)))
            && Number(rows[7]![2]) === 1
            && [first, second].every((row) => row.length === 35 && Number.isFinite(Number(row[6])))
            && timestamp(second) - timestamp(first) === 3_600_000;
        expect(valid).toBe(accept);
    });
}
