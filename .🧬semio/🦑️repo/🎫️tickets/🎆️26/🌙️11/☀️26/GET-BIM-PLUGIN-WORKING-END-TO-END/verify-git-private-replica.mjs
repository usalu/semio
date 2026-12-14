import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {Database} from "bun:sqlite";

const hash = (value) => createHash("sha256").update(value).digest("hex");
function verified(path, digest) {
    const bytes = readFileSync(path);
    assert.equal(hash(bytes), digest, path);
    return bytes.toString();
}
const generated = join(import.meta.dir, "🗑️generated");
const recovery = join(generated, "managed-recovery-candidate");
const privatePolicy = join(generated, "git-private-boundary");
const overlays = new Map();
function add(path, contents) {
    const json = path.endsWith(".json");
    overlays.set(resolve(path), json
        ? {contents: "export default " + JSON.stringify(JSON.parse(contents)) + ";", loader: "js"}
        : {contents, loader: path.endsWith(".mjs") ? "js" : "ts"});
}
for (const [file, preimage, , postimage] of JSON.parse(verified(join(recovery, "updates.json"), "b7cd745773be29b20b6f895d3dcb8a9b0cd0181b327d9b5e8795e6e624cd297c"))) {
    verified(resolve(file), preimage);
    add(file, verified(join(recovery, "tree", file), postimage));
}
const manifest = "8556782afe37cbf0dc53a5e5ca1dded464d79f52a35b69483b1d42d0d68e9a8b";
for (const {path, preimage, postimage, file} of JSON.parse(verified(join(privatePolicy, "manifest.json"), manifest))) {
    verified(resolve(path), preimage);
    const contents = verified(join(privatePolicy, file), postimage);
    if (path.endsWith(".ts")) add(path, contents);
}
const escape = (path) => path.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const filter = new RegExp("^(?:" + [...overlays.keys()].map(escape).join("|") + ")$");
const observed = new Set();
plugin({name: "exact-private-replica", setup(builder) {
    builder.onLoad({filter}, ({path}) => {
        const overlay = overlays.get(path);
        assert.ok(overlay, path);
        observed.add(path);
        return overlay;
    });
}});
const shared = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const pathOf = (path) => pathToFileURL(join(shared, path)).href;
const boundary = "🚧️boundary/🟦️.ts", replica = "🔁️replica/🛬️materialise/🟦️.ts";
const {compileIgnoreV1, gitPrivateV1, sharedV1, scanSharedV1} = await import(pathOf(boundary));
const scanOnly = process.argv[2] === "--scan-only";
assert.ok(process.argv.length === 2 || (process.argv.length === 3 && scanOnly));
assert.ok(observed.has(join(shared, boundary)));
const fixture = await Bun.file(new URL("./git-private-replica-cases.json", import.meta.url)).json();
const workspace = mkdtempSync(join(generated, "git-private-runtime-"));
const events = [];
const ignore = compileIgnoreV1("");
const db = new Database(":memory:", {strict: true});
try {
    const classify = db.query("SELECT instr('/' || lower(?1) || '/', '/.git/') > 0 AS private");
    for (const [expected, paths] of [[true, fixture.private], [false, fixture.public]]) {
        for (const path of paths) {
            assert.equal(Boolean(classify.get(path).private), expected, path);
            assert.equal(gitPrivateV1(path), expected, path);
            assert.equal(sharedV1(path, false, ignore), !expected, path);
            const file = join(workspace, path);
            mkdirSync(dirname(file), {recursive: true});
            writeFileSync(file, "untouched " + path);
        }
    }
    if (!scanOnly) {
        const {materialise, prune} = await import(pathOf(replica));
        const {NO_REFUSED_PATHS_V1} = await import(pathOf("🛡️resilience/🟦️.ts"));
        assert.ok(observed.has(join(shared, replica)));
        const files = new Map(fixture.private.map(path => [path, {operation:"put", hlc:"old"}]));
        const instance = {
            settings:{worktree:workspace, storeRoot:join(workspace, "store"), now:() => 1000},
            ignore, files,
            folds:{find:() => { throw Error("Rejected private path reached case handling"); }},
            refusedPaths:{record:NO_REFUSED_PATHS_V1, dirty:false},
            failures:{note:() => ({announce:true, count:1})}, trust:{failure:() => false},
            noted:new Set(), say:event => events.push(event),
        };
        for (const path of fixture.private) {
            for (const operation of ["put", "link", "delete"]) {
                const entry = {operation, hlc:"new", sha256:"a".repeat(64), bytes:1, executable:false, target:"../notes/git"};
                assert.equal(await materialise(instance, path, entry, true), "dropped", operation + " " + path);
                assert.equal(readFileSync(join(workspace, path), "utf8"), "untouched " + path);
            }
        }
        const empty = join(workspace, ".git", "prune-test");
        mkdirSync(empty);
        await prune(instance, empty);
        assert.ok(existsSync(empty), "private empty directory survived prune");
    }
    const scan = await scanSharedV1(workspace, ignore);
    assert.deepEqual(scan.entries.map(row => row.path).sort(), [...fixture.public].sort());
    if (!scanOnly) assert.equal(events.length, fixture.private.length * 3);
    console.log(JSON.stringify({manifest, scans:1, privateScanned:0, rejectedInbound:scanOnly ? null : events.length, publicScanned:fixture.public.length, independentClassifier:"SQLite"}));
} finally {
    db.close();
    rmSync(workspace, {recursive:true, force:true});
}
