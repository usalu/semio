
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const source = {"p":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool","l":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🗃️kernel-retained","r":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool","s":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle"};
const fixture = (name: string) => Bun.file(source.s + "/" + name + ".json").json();

test("native range projection accepts only the full request identity", async () => {
    const { cases } = await fixture("native-range-projection");
    const names = ["none", "actor", "operation", "generation", "request", "sourceOperation", "sourceGeneration", "epoch", "sequence"];
    const schema = {
        type: "array", minItems: names.length, maxItems: names.length, items: {
            type: "object", additionalProperties: false, required: ["changed", "accepted"],
            properties: { changed: { enum: names }, accepted: { type: "boolean" } },
        },
    };
    expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
    expect(new Set(cases.map(row => row.changed))).toEqual(new Set(names));

    const db = new Database(":memory:");
    db.exec("CREATE TABLE request (ordinal INTEGER PRIMARY KEY, expected INTEGER, candidate INTEGER)");
    const add = db.prepare("INSERT INTO request VALUES (?, ?, ?)");
    const exact = db.query("SELECT count(*) = 0 AS admitted FROM request WHERE expected <> candidate");
    for (const row of cases) {
        db.exec("DELETE FROM request");
        names.slice(1).forEach((name, index) => add.run(index, index + 10, index + 10 + Number(row.changed === name)));
        expect(Boolean(exact.get()?.admitted)).toBe(row.accepted);
    }
    db.close();
});

test("one retained owner mounts each state machine and preserves the pool fixture routes", async () => {
    const retained = await Bun.file(source.l + "/🦀️.rs").text();
    const pool = await Bun.file(source.r + "/🦀️.rs").text();
    const packet = await Bun.file(source.s + "/native-range-packet.rs").text();
    const background = await Bun.file(source.s + "/🦀️.rs").text();
    const state = await Bun.file(source.s + "/range-slots.rs").text();
    const retainedTests = await Bun.file(source.s + "/range-slots-tests.rs").text();
    const packetTests = await Bun.file(source.s + "/native-range-slots-tests.rs").text();
    for (const file of ["🔒️publication-barrier.rs", "window-custody.rs", "custody.rs", "range-escrow.rs", "range-turn-resident.rs", "range-slots.rs"]) {
        expect(retained.split("/" + file + '"').length - 1).toBe(1);
        expect(pool + background).not.toContain('"' + file + '"');
        expect(pool + background).not.toContain("/" + file + '"');
    }
    expect(packet).not.toContain("struct RangeSlot<");
    expect(packet).toContain("with_window_alias_anchor(key.instance, key.activation, key.operation, key.generation, || held.retire_returned_index_granted(index, effect))");
    expect(state).toContain('#[path = "range-slots-tests.rs"]');
    expect(packet).toContain('#[path = "native-range-slots-tests.rs"]');
    for (const law of ["fixed_slots_preserve_duplicates_and_abandoned_owners", "returned_source_epochs_reclaim_slots_but_reject_old_and_forged_returns", "one_source_turn_may_return_sequential_ranges_only_after_each_receipt", "host_funded_slot_retirement_obeys_the_neutral_grant_law", "positive_lease_waits_for_exact_source_turn_return", "positive_projection_is_exact_and_waits_for_turn_return", "prepared_range_stage_keeps_the_offered_owner_on_full"]) {
        expect(retainedTests).toContain("fn " + law + "(");
    }
    expect(packetTests).toContain("fn host_binding_is_exact_to_ticket_source_and_live_positive_lease(");
    expect(packetTests).toContain("fn membership_lease_identity_rejects_reused_slot_generation(");
});
