import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";

const stage = join(import.meta.dir, "🗑️generated", "snapshot-custody-ledger");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
const raw = readFileSync(join(stage, "updates.json"));
assert.equal(hash(raw), "5097baffd297f6259ebda4c365acd4cc2290c9920bbfc3139cc58754e80a5283");
const rows: [string, string, string, string][] = JSON.parse(raw.toString());
for (const [path, live, base, post] of rows) {
    assert.equal(hash(readFileSync(path)), live);
    assert.equal(live, base);
    assert.equal(hash(readFileSync(join(stage, "tree", path))), post);
}
const [policy] = rows.find(([path]) => path.endsWith("/🔣️policy.json"))!;
const [fixtures] = rows.find(([path]) => path.includes("/🧫️fixtures/"))!;
const root = dirname(resolve(policy));
const current = JSON.parse(readFileSync(policy, "utf8"));
const revised = JSON.parse(readFileSync(join(stage, "tree", policy), "utf8"));
const vectors = JSON.parse(readFileSync(join(stage, "tree", fixtures), "utf8")).classification;
const schema = JSON.parse(readFileSync(join(root, "🧬️schema/🔣️.json"), "utf8"));
const verify = new Ajv({strict: true, allowUnionTypes: true}).compile(schema);
assert.equal(verify(revised), true, JSON.stringify(verify.errors));
const ledger = await import(pathToFileURL(join(root, "🟦️.ts")).href);
const before = ledger.readCacheLedgerV1(current);
const after = ledger.readCacheLedgerV1(revised);
for (const {root, path, kind, id} of vectors) {
    const found = ledger.classifyCachePathV1(after, root, path);
    assert.equal(found.kind, kind, path);
    if (id !== undefined) assert.equal(found.id, id, path);
}
assert.equal(ledger.classifyCachePathV1(before, "host", ".snapshot-leases").kind, "undeclared");
assert.equal(ledger.classifyCachePathV1(after, "host", "3f08").id, "source-snapshots");
assert.equal(ledger.classifyCachePathV1(after, "host", ".snapshot-leases-old").kind, "undeclared");
const area = after.areas.find((entry: {id: string}) => entry.id === "source-snapshot-leases");
assert.equal(area.kind, "control");
assert.equal(area.managed.owner, "control");
assert.equal(area.collect, undefined);

const library = resolve(root, "../../..");
const runnerPath = join(library, "🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts");
const runner = await import(pathToFileURL(runnerPath).href);
const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "snapshot-custody-fixture-"));
try {
    const workspace = join(temp, "workspace");
    const dirs = ["host/.snapshot-leases", "host/3f08", "host/abandoned"];
    for (const dir of dirs) mkdirSync(join(workspace, dir), {recursive: true});
    writeFileSync(join(workspace, "host/.snapshot-leases/held.sqlite"), "test only");
    const local = (state: typeof after) => ({...state, roots: {...state.roots, host: {...state.roots.host, directory: "host"}}});
    assert.deepEqual(await runner.undeclaredEntriesV1(workspace, local(before), "host"), [".snapshot-leases", "abandoned"]);
    assert.deepEqual(await runner.undeclaredEntriesV1(workspace, local(after), "host"), ["abandoned"]);
    console.log("Pinned cache policy passed: Ajv, classification vectors and real undeclared traversal preserve source lock custody");
} finally {
    rmSync(temp, {recursive: true, force: true});
}
