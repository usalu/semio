
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { appendClaimEventV1, foldClaimEventsV1, readClaimEventsV1, readClaimEventsAsyncV1, type ClaimEventV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import sample from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🧫️fixtures/capped-refresh.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🧪️tests/🧫️fixtures/capped-refresh.schema.json" with { type: "json" };

test("a later-origin release ranks first in a warm read and in the bounded reference", async () => {
    expect(new Ajv({ strict: true }).validate(schema, sample)).toBe(true);
    const db = new Database(":memory:");
    db.exec("CREATE TABLE entry (id TEXT PRIMARY KEY, at_ms INTEGER, agent TEXT, path TEXT, kind TEXT)");
    const add = db.prepare("INSERT INTO entry VALUES (?, ?, ?, ?, ?)");
    for (const { event } of [...sample.initial, sample.arrival]) {
        add.run(event.id, event.atMs, event.agent, event.path, event.kind);
    }
    const ids = db.query("SELECT id FROM entry ORDER BY at_ms DESC, id DESC LIMIT ?").values(sample.maximum).flat();
    expect(ids).toEqual(sample.latest);
    expect(db.query("SELECT kind FROM entry WHERE path = ? ORDER BY at_ms DESC, id DESC LIMIT 1").values(sample.target).flat()).toEqual(["released"]);
    db.close();

    const generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated";
    await mkdir(generated, { recursive: true });
    const scratch = await mkdtemp(join(generated, "claims-"));
    try {
        const dirs = ["a", "z"].map(origin => join(scratch, origin));
        for (const row of sample.initial) expect(appendClaimEventV1(join(scratch, row.directory), row.event as ClaimEventV1)).toBeString();
        const memo = new Map();
        await readClaimEventsAsyncV1(dirs, { known: memo });
        expect(appendClaimEventV1(join(scratch, sample.arrival.directory), sample.arrival.event as ClaimEventV1)).toBeString();
        for (const ordered of [dirs, [...dirs].reverse()]) {
            const sync = readClaimEventsV1(ordered);
            const asynchronous = await readClaimEventsAsyncV1(ordered, { known: memo });
            expect(sync.events.map(event => event.id)).toEqual(sample.complete);
            expect(asynchronous.events.map(event => event.id)).toEqual(sample.complete);
            expect(foldClaimEventsV1(asynchronous.events, sample.nowMs).claims.some(claim => claim.path === sample.target)).toBe(false);
        }
    } finally {
        await rm(scratch, { recursive: true, force: true });
    }
});
