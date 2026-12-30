const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { DatabaseSync } = require("node:sqlite");
const cases = require("./command-ingress-retention-dec29.json");
const db = new DatabaseSync(":memory:");
const admission = db.prepare(`SELECT CASE
    WHEN ? <> ? THEN 0
    WHEN ? = 1 AND ? = 0 AND ? = 0 THEN 0
    ELSE 1
END AS retires`);
const hasRetentionGuard = (source) =>
    /owner\.gives_way_to\(cursor\.instance, &self\.close_instances\)/.test(source);
const root = process.argv[2] ?? process.cwd();
const turn = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn";
const ingress = fs.readFileSync(path.join(root, turn, "⌨️command-ingress-turn/🦀️.rs"), "utf8");
const owners = fs.readFileSync(path.join(root, turn, "🔌️extension-invocation-and-command-ingress/🦀️.rs"), "utf8");
for (const row of cases) {
    const { retires } = admission.get(row.active, row.incoming, +row.complete, +row.closing, +row.outputClosing);
    assert.equal(Boolean(retires), row.retire, row.name);
}
db.close();
assert.ok(hasRetentionGuard(ingress), "a different inbound cursor must consult the complete command retention guard");
assert.match(owners, /command_ingress_owner_cursor\(self\)\.instance == instance\s*&& !self\.exchange_may_run\(closing_instances\)/);
console.log(`${cases.length} neutral admission cases agree with SQLite, and the mounted ingress uses the tested owner guard.`);
