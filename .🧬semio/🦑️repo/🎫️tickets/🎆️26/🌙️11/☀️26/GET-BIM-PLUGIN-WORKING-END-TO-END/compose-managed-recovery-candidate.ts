import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, isAbsolute, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const target = join(generated, "managed-recovery-candidate");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value;
}
type Entry = {path: string; live: string; post: string; body: Buffer};
const bytes = new Map<string, Entry>();
function add(path: string, live: string, post: string, body: Buffer) {
    if (isAbsolute(path) || path.includes("\\") || path.split("/").some(part => part === "" || part === "." || part === "..")) throw Error("Invalid source " + path);
    if (bytes.has(path)) throw Error("Duplicate source " + path);
    verified(path, live);
    if (hash(body) !== post) throw Error("Unexpected postimage " + path);
    bytes.set(path, {path, live, post, body});
}
if (existsSync(target)) throw Error("Stage already exists");
for (const [stage, pin] of [
    ["host-sampling-build-recovery", "6a0d70b7a7af5c1bed1d727ffb6f608629f2b7849228e6de49f3086b7b3d53ba"],
    ["snapshot-custody-ledger", "5097baffd297f6259ebda4c365acd4cc2290c9920bbfc3139cc58754e80a5283"],
]) {
    const dir = join(generated, stage);
    const rows: [string, string, string, string][] = JSON.parse(verified(join(dir, "updates.json"), pin).toString());
    for (const [path, live, , post] of rows) add(path, live, post, verified(join(dir, "tree", path), post));
}
const state = join(generated, "state-opening-repair");
const meta = JSON.parse(verified(join(state, "manifest.json"), "32a5e5d12325f3832137e59a7f9ed2982aa2914a1f22a043c5793550d6f815b9").toString());
add(meta.path, meta.preimage, meta.postimage, verified(join(state, "opening.ts"), meta.postimage));
if (bytes.size !== 13) throw Error("Unexpected recovery scope");
const pending = mkdtempSync(target + "-");
for (const {path, body} of bytes.values()) {
    const out = join(pending, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
}
const manifest = JSON.stringify([...bytes.values()].map(({path, live, post}) => [path, live, live, post])) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest), paths: bytes.size}));
