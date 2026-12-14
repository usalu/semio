import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdirSync, mkdtempSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, "zfj-house-bcf-and-paid-slab-bridge-links");
const target = join(generated, "house-slab-bridge-no-hit-regression-valid");
const hash = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
function verified(path: string, pin: string) {
    const bytes = readFileSync(path);
    if (hash(bytes) !== pin) throw Error("Changed input " + path);
    return bytes.toString();
}
function index(source: string[], marker: string) {
    const matches = source.flatMap((line, number) => line.includes(marker) ? [number] : []);
    if (matches.length !== 1) throw Error("Changed test anchor " + marker);
    return matches[0];
}
function wrap(source: string[], from: string, through: string, guard: string) {
    const start = index(source, from);
    const count = index(source, through) - start + 1;
    if (count < 1) throw Error("Reversed test anchors");
    const body = source.slice(start, start + count).map(line => "    " + line);
    source.splice(start, count, "            if " + guard + " {", ...body, "            }");
}
const inventory: [string, string, string, string][] = JSON.parse(verified(join(stage, "inventory.json"), "f98812c5f9245aed85b8ace942437800e5844d2bf51d8c375ea38429db8edd46"));
const row = inventory.find(([path]) => path.endsWith("/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs"));
if (!row || existsSync(target)) throw Error("Unexpected bridge fixture state");
const [path, live, base] = row;
verified(path, live);
const source = verified(join(stage, "tree", path), base).split("\n");
const candidate = index(source, 'refined.expect("House bridge candidate")');
source[candidate] = "            let (active, total) = if refined.is_some() { (n + h + 2, n + h + 2) } else { (n, n + h) };";
const expected = source.splice(index(source, "let mut expected_nodes = original_nodes.clone();"), 1)[0].replace("original_nodes.clone()", "original_nodes");
source.splice(candidate + 1, 0, expected);
const m = index(source, "let m = n + hole_local;");
source[m] = source[m].replaceAll("original_nodes[", "expected_nodes[");
wrap(source, "let m = n + hole_local;", "expected_nodes[bridge_next].previous = v2;", "let Some((hole_local, outer_bridge)) = refined");
wrap(source, 'expect("bridge edit start turn")', 'expect("fenced raw turn")', "refined.is_some()");
wrap(source, "let mut cancelled = caller.turn(grant", "assert!(cancelled.is_none());", "refined.is_some()");
const extent = index(source, 'expect("bridged extent turn")');
source[extent] = source[extent].replace("Some((0, n + h + 2, n + h + 2))", "Some((0, active, total))");
const cycle = index(source, "for _ in 0..actual_nodes.len()");
source[cycle] = source[cycle].replace("actual_nodes.len()", "active");
const result = source.join("\n");
const pending = mkdtempSync(target + "-");
const destination = join(pending, "tree", path);
mkdirSync(dirname(destination), {recursive: true});
writeFileSync(destination, result);
const manifest = JSON.stringify([[path, live, base, hash(result)]]) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest)}));
