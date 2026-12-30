import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import { apply, begin, observe } from "./compare-intent-lifetime.mjs";

const read = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const fixtures = read("./compare-intent-lifetime-fixtures.json");
const validate = new Ajv2020({strict:true}).compile(read("./compare-intent-lifetime.schema.json"));
assert.ok(validate(fixtures),JSON.stringify(validate.errors));
let checked = 0;
for (const fixture of fixtures) {
    const db = new DatabaseSync(":memory:");
    db.exec("CREATE TABLE state (instance INTEGER, owner TEXT, pending TEXT, phase TEXT, report TEXT, report_owner TEXT, active INTEGER)");
    const owner = source => JSON.stringify([source.instance,source.document,source.revision]);
    db.prepare("INSERT INTO state (instance,owner) VALUES (?,?)").run(fixture.initial.instance,owner(fixture.initial));
    const sql = {
        revision: "UPDATE state SET owner=:owner, pending=CASE WHEN owner=:owner THEN pending END, phase=CASE WHEN owner=:owner THEN phase END, active=CASE WHEN owner=:owner THEN active END WHERE instance=:instance",
        start: "UPDATE state SET pending=:id, phase='picker' WHERE owner=:owner AND :id IS NOT NULL",
        picked: "UPDATE state SET phase='decode' WHERE owner=:owner AND pending=:id AND phase='picker'",
        finish: "UPDATE state SET report=:id, report_owner=:owner, pending=NULL, phase=NULL, active=NULL WHERE owner=:owner AND pending=:id AND phase='decode'",
        cancel: "UPDATE state SET pending=NULL, phase=NULL WHERE owner=:owner AND pending=:id",
        clear: "UPDATE state SET pending=NULL, phase=NULL, report=NULL, report_owner=NULL, active=NULL WHERE owner=:owner",
        row: "UPDATE state SET active=:row WHERE owner=:owner AND report_owner=owner AND report=:id AND :row BETWEEN 0 AND 99"
    };
    const queries = Object.fromEntries(Object.entries(sql).map(([name, text]) => {
        const statement = db.prepare(text);
        statement.setAllowUnknownNamedParameters(true);
        return [name, statement];
    }));
    const current = db.prepare("SELECT pending, report, CASE WHEN report_owner=owner THEN 'current' WHEN report IS NULL THEN 'empty' ELSE 'stale' END AS shown, active FROM state");
    let tracked = begin(fixture.initial);
    for (const [event, expected] of fixture.steps) {
        const result = apply(tracked,event);
        assert.deepEqual(observe(result),expected,fixture.name+" / "+event.kind);
        tracked = result.state;
        const changed = queries[event.kind].run({owner:owner(event.source),instance:event.source.instance,id:event.id,row:event.row??null}).changes;
        const {pending,report,shown,active} = current.get();
        assert.deepEqual([changed===1,pending,report,shown,active],expected,fixture.name+" / "+event.kind);
        ++checked;
    }
    db.close();
}
console.log("Compare intent model and independent SQLite transitions agreed on",checked,"events.");
