import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { isDeepStrictEqual } from "node:util";

const vectors = await Bun.file(import.meta.dir + "/bim-schedule-blank-fixture.vectors.json").json();
const source = await Bun.file(import.meta.dir + "/🗑️generated/bim-schedule-acceptance-stage/bim-acceptance-gaps.ts").text();
const start = source.indexOf('    id: "sheet-first-schedule-place"');
const end = source.indexOf('    id: "sheet-displayed-ceiling-plan"', start);
if (start < 0 || end < 0) throw Error("Missing staged scenario");
const fragment = source.slice(start, end);
const body = fragment.slice(fragment.indexOf("    async run(driver) {") + "    async run(driver) {".length, fragment.lastIndexOf("    },"));
const code = new Bun.Transpiler({ loader: "ts" }).transformSync("return async function(driver) {" + body + "};");
const execute = new Function("mountedSchedulePlaceV1", "openFile", "openWith", "chooseBim", "join", "isDeepStrictEqual", code);

test("blank fixture is selected through the public reset before the first export", async () => {
    using db = new Database(":memory:");
    const oracle = db.query("SELECT json_type(?1,'$.spaces') = 'object' AND (SELECT count(*) FROM json_each(?1,'$.spaces')) = 0 AS accepted");
    for (const row of vectors.cases) for (const language of ["en", "de"]) {
        expect(Boolean((oracle.get(JSON.stringify(row)) as { accepted: number }).accepted), row.name).toBe(row.accepted);
        let reset = false, calls: string[] = [];
        const prior = { spaces: row.spaces, schedules: row.schedules, sheets: {}, viewports: {} };
        if (!("spaces" in row)) delete prior.spaces;
        const prepared = { ...prior, sheets: { paper: {} }, schedules: { ...row.schedules, added: { name: "Schedule Place Witness", category: "Space" } } };
        const driver = {
            language, out: "/tmp", show: async (window: string) => { calls.push("show:" + window); }, boot: async () => { calls.push("boot"); reset = true; },
            action: async (_window: string, id: string) => { calls.push(id); },
            download: async (name: string, action: () => Promise<void>) => {
                calls.push("download");
                if (!reset) throw Error("first export occurred before reset");
                await action();
                return Buffer.from(JSON.stringify(name.includes("initial") ? prior : prepared));
            },
        };
        const run = execute(async () => ({ screenshot: "witness.png" }), () => {}, () => {}, () => {}, () => {}, isDeepStrictEqual);
        let accepted = true;
        try { await run(driver); } catch { accepted = false; }
        expect(accepted, row.name).toBe(row.accepted);
        expect(calls[0], row.name).toBe("boot");
        if (row.accepted) expect(calls.at(-1), row.name).toBe("show:sheet");
    }
});

test.skipIf(!Bun.env.BIM_HOUSE_FIXTURE)("frozen House is not a blank room schedule fixture", async () => {
    const fixture = Bun.env.BIM_HOUSE_FIXTURE;
    if (!fixture) throw Error("Set BIM_HOUSE_FIXTURE to the frozen House snapshot");
    const model = await Bun.file(fixture).text();
    using db = new Database(":memory:");
    const counts = db.query("SELECT (SELECT count(*) FROM json_each(?1,'$.spaces')) AS spaces, (SELECT count(*) FROM json_each(?1,'$.schedules')) AS schedules").get(model);
    expect(counts).toEqual({ spaces: 12, schedules: 7 });
});
