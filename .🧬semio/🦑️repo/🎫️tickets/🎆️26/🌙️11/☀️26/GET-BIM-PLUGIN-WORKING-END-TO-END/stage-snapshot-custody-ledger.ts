import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const target = join(generated, "snapshot-custody-ledger");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const ledger = library + "/⚡️caching/💾️storage/🧾️ledger";
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
function insert(body: string, marker: string, content: string) {
    if (body.split(marker).length !== 2) throw Error("Missing unique anchor " + marker);
    return body.replace(marker, () => content + marker);
}
if (existsSync(target)) throw Error("Stage already exists");
const sourceLease = library + "/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
const source = readFileSync(sourceLease, "utf8");
if (!source.includes('join(dirname(dirname(resolve(base))),".snapshot-leases")')) throw Error("Snapshot lock directory changed");
const policy = ledger + "/🔣️policy.json";
const policyPin = "326dee6f2070264e8d6325b5d02084f1005e662ca17a7ac8c4879fed3a6fdde4";
const fixtures = ledger + "/🧪️tests/🧫️fixtures/🔣️.json";
const fixturesPin = "76f865ae615d12fe4aa22691beb05dba4c4634065e69a3fe2d799ec8e610fa59";
const area = {
    id: "source-snapshot-leases",
    root: "host",
    kind: "control",
    directory: ".snapshot-leases",
    managed: {owner: "control"},
    writers: [sourceLease],
    purpose: {
        en: "Host-wide lock custody for source snapshot bases and lanes, managed by the snapshot lease owner.",
        de: "Rechnerweite Sperrverwaltung für Basisverzeichnisse und Spuren der Quell-Schnappschüsse durch deren Lease-Verwaltung.",
    },
};
const policyBody = insert(verified(policy, policyPin), '    {\n      "id": "source-snapshots",', JSON.stringify(area, null, 2).split("\n").map(line => "    " + line).join("\n") + ",\n");
const paths = [".snapshot-leases", ".snapshot-leases/held.sqlite"];
const cases = paths.map(path => ({root: "host", path, kind: "area", id: area.id}));
const fixtureMarker = '    {\n      "root": "repository",\n      "path": "go",';
const fixturesBody = insert(verified(fixtures, fixturesPin), fixtureMarker, cases.map(row => JSON.stringify(row, null, 2).split("\n").map(line => "    " + line).join("\n")).join(",\n") + ",\n");
const changes = [
    {path: policy, preimage: policyPin, body: policyBody},
    {path: fixtures, preimage: fixturesPin, body: fixturesBody},
];
const pending = mkdtempSync(target + "-");
for (const {path, body} of changes) {
    const out = join(pending, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
}
const manifest = JSON.stringify(changes.map(({path, preimage, body}) => [path, preimage, preimage, hash(body)])) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest), paths: changes.length}));
