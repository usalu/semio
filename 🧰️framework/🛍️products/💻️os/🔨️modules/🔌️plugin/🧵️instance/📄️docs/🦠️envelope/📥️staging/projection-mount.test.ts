import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./projection-mount.fixture.json" with { type: "json" };

test("the projection mount law requires closed metadata and funded release", () => {
    using db = new Database(":memory:");
    const outcome = db.query<{ finished: number; released: number }, [number, number, number]>(
        "select (not ?1 or (not ?2 and ?3)) as finished, (?1 and not ?2 and ?3) as released",
    );
    for (const row of cases) {
        expect(outcome.get(Number(row.present), Number(row.metadata), Number(row.funded))).toEqual({
            finished: Number(row.finished),
            released: Number(row.released),
        });
    }
});
