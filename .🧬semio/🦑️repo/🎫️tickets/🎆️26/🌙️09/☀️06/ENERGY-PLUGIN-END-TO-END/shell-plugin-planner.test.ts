
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const route = {"a":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat","p":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧲️shell-plugins","s":"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔀️shell-actions"};
const fixture = route.s.replace(/[^/]+$/, "🎞️frame-worker/plugin-group-unload.cases.json");

test("current residents protect their full transitive dependency closure", async () => {
    const cases = await Bun.file(fixture).json();
    const strings = { type: "array", items: { type: "string" } };
    const owners = { type: "array", items: { type: "array", minItems: 2, maxItems: 2, items: [{ type: "string" }, strings] } };
    const schema = {
        type: "array", items: {
            type: "object", additionalProperties: false,
            required: ["name", "selected", "protected", "residents", "catalog", "retire", "retain"],
            properties: { name: { type: "string" }, selected: strings, protected: strings, residents: owners, catalog: owners, retire: strings, retain: strings },
        },
    };
    expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
    const db = new Database(":memory:");
    db.exec("CREATE TABLE entry (id TEXT PRIMARY KEY, needs TEXT); CREATE TABLE selected (id TEXT PRIMARY KEY); CREATE TABLE protection (id TEXT PRIMARY KEY)");
    const add = db.prepare("INSERT OR REPLACE INTO entry VALUES (?,?)");
    const select = db.prepare("INSERT OR IGNORE INTO selected VALUES (?)");
    const protect = db.prepare("INSERT OR IGNORE INTO protection VALUES (?)");
    const classify = db.query("WITH RECURSIVE protected(id) AS (SELECT id FROM protection UNION SELECT child.value FROM protected p JOIN entry e ON e.id=p.id,json_each(e.needs) child) SELECT e.id, p.id IS NOT NULL AS retained FROM selected s JOIN entry e ON e.id=s.id LEFT JOIN protected p ON e.id=p.id ORDER BY e.id");
    for (const row of cases) {
        db.exec("DELETE FROM entry; DELETE FROM selected; DELETE FROM protection");
        for (const [id, needs] of [...row.catalog, ...row.residents]) add.run(id, JSON.stringify(needs));
        for (const id of row.selected) select.run(id);
        const selected = new Set(row.selected);
        for (const [id] of row.residents) if (!selected.has(id)) protect.run(id);
        for (const id of row.protected) protect.run(id);
        const actual = classify.all();
        expect(actual.filter(owner => owner.retained).map(owner => owner.id)).toEqual(row.retain);
        expect(actual.filter(owner => !owner.retained).map(owner => owner.id)).toEqual(row.retire);
    }
    db.close();
});

test("shell dispatch uses the plugin-owned planner and keeps the original fixture routes", async () => {
    const actions = await Bun.file(route.a + "/🦀️.rs").text();
    const owner = await Bun.file(route.p + "/🦀️.rs").text();
    const plan = await Bun.file(route.a + "/🧮️group-planning.rs").text();
    expect(actions).toContain("use semio_renderer_wgpu_shell_plugins::group_planning::*;");
    expect(owner).toContain('/🧮️group-planning.rs"]');
    expect(owner).toContain("pub mod group_planning;");
    expect(actions).not.toContain("fn plan_plugin_group_retirement(");
    expect(plan).toContain("fn plan_plugin_group_retirement(");
    expect(plan).toContain("fn native_direct_replacement_validates_all_resident_pins()");
    expect(plan).toContain("fn browser_reload_publishes_only_independent_admitted_branches()");
    expect(plan).toContain("fn native_group_catalog_resume_matches_portable_cases()");
});
