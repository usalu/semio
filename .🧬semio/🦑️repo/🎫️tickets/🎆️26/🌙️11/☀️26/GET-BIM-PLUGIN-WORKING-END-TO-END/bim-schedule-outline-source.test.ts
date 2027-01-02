import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { basename, join } from "node:path";
import { isBimScheduleOutlineOutputV1, scheduleOutlineSourceLayersV1 } from "./bim-schedule-outline-source.ts";
import { predecessor, successorSourceLayers } from "./bim-release-successor.ts";
import vectors from "./bim-schedule-outline-source.vectors.json";

test("the alternate source owns only its product and final tooling checkpoints", () => {
    const root = import.meta.dirname;
    const generated = join(root, "🗑️generated");
    const layers = scheduleOutlineSourceLayersV1(root);
    const original = successorSourceLayers(root, predecessor.selectionPin);
    const actual = ["bim-candidate-source.json", ...layers.map(row => basename(row.output))];
    expect(actual).toEqual(vectors.map(row => row.checkpoint));
    expect(layers.slice(0, 5)).toEqual(original.slice(0, 5));
    expect(layers[6].review).toEqual(original[6].review);
    expect(layers[6].reviewPin).toEqual(original[6].reviewPin);
    using db = new Database(":memory:");
    const query = db.query("SELECT value ->> '$.checkpoint' AS checkpoint FROM json_each(?1) WHERE value ->> '$.common' = 0");
    const owned = new Set((query.all(JSON.stringify(vectors)) as { checkpoint: string }[]).map(row => row.checkpoint));
    for (const checkpoint of actual) expect(isBimScheduleOutlineOutputV1(generated, join(generated, checkpoint))).toEqual(owned.has(checkpoint));
    for (const checkpoint of original.slice(-2)) expect(isBimScheduleOutlineOutputV1(generated, checkpoint.output)).toBe(false);
    expect(isBimScheduleOutlineOutputV1(generated, join(generated, "other", actual[7]!))).toBe(false);
    expect(isBimScheduleOutlineOutputV1(generated, generated + "/../" + actual[7])).toBe(false);
});
