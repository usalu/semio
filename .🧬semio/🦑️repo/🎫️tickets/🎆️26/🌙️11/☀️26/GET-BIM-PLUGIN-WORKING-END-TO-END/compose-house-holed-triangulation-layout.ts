import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfc-house-bcf-slab-type-and-ring-layout");
const target = join(generated, "house-holed-triangulation-layout-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "ebc86868a525d13ae348e16e065cc1fb1929527005a1adf687bd3fb7a52e7c13"));
const desired = [
  [
    "ifc-holed-slab-triangulation-layout",
    "8ea18202828a3cb4238ab2a72bfb4483e8f6c496456a3154935c9724439c6ef5",
    "/🧊️element-solids/⬜️slabs/🦀️.rs",
    "47eb85e956ed91d52320f078cf9c4ec4f3cc9d1e5ea81d33a9f2d501473362f1",
    "ifc-holed-slab-ring-layout",
    "b8f7de5a280aba7595fa9a198a2ced657043e9ce9a39f23de5361c2b117c1305"
  ],
  [
    "ifc-holed-slab-triangulation-layout-test",
    "84f916196174180cf4a4ac30aa29c80be42ba46f60e6182d200485c49ef861bf",
    "/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs",
    "e253814fb0323de144282f80d1347d1bb51e4a8a8236e8d65cbc4db9ccc968cd",
    "ifc-holed-slab-ring-layout-test",
    "0e5d0414b2c237414ba2f9a126dd8908fa63ddf2576096f2d8dd8c393645ac81"
  ]
];
type Hunk = {start: number; end: number; lines: string[]};
const split = (source: string) => source.match(/[^\n]*\n|[^\n]+$/g) ?? [];
function hunks(before: string, after: string) {
    const changes: Hunk[] = [];
    let line = 0, pending: Hunk | undefined;
    for (const part of diffLines(before, after)) {
        const lines = split(part.value);
        if (!part.added && !part.removed) {
            if (pending) changes.push(pending);
            pending = undefined;
            line += lines.length;
        } else {
            pending ??= {start: line, end: line, lines: []};
            if (part.removed) pending.end = line += lines.length;
            else pending.lines.push(...lines);
        }
    }
    if (pending) changes.push(pending);
    return changes;
}
function merge(before: string, source: string, current: string, path: string) {
    if (before === current) return source;
    const planned = hunks(before, source), existing = hunks(before, current);
    const additions = planned.filter(a => {
        for (const b of existing) {
            if (a.start === b.start && a.end === b.end && a.lines.join("") === b.lines.join("")) return false;
            const overlap = a.start === a.end ? b.start <= a.start && a.start <= b.end :
                b.start === b.end ? a.start <= b.start && b.start <= a.end : Math.max(a.start, b.start) < Math.min(a.end, b.end);
            if (overlap) throw Error("Overlapping local changes " + path + " " + JSON.stringify([a.start, a.end, b.start, b.end]));
        }
        return true;
    });
    const combined = split(before);
    for (const {start, end, lines} of [...existing, ...additions].sort((a,b) => b.start - a.start)) combined.splice(start, end - start, ...lines);
    return combined.join("");
}
if (existsSync(target)) throw Error("Stage already exists");
const updates = desired.map(([stage, pin, suffix, ancestor, baseStage, basePin]) => {
    const dir = join(generated, stage);
    const rows: Row[] = JSON.parse(verified(join(dir, "updates.json"), pin));
    const [branch] = rows.filter(([p]) => p.endsWith(suffix));
    if (!branch) throw Error("Missing geometry " + stage);
    const [path, live, previous, final] = branch;
    if (previous !== ancestor) throw Error("Geometry predecessor changed " + path);
    const held = inventory.find(([p]) => p === path);
    if (held?.[1] !== live) throw Error("Live base changed " + path);
    verified(path, live);
    const current = verified(join(full, "tree", path), held[2]);
    const staged = verified(join(dir, "tree", path), final);
    const before = held[2] === ancestor ? current : (() => {
        const parent = join(generated, baseStage);
        const baseRows: Row[] = JSON.parse(verified(join(parent, "updates.json"), basePin));
        if (!baseRows.some(([p, l, , base]) => p === path && l === live && base === ancestor)) throw Error("Unbound shared ancestor " + path);
        return verified(join(parent, "tree", path), ancestor);
    })();
    const body = merge(before, staged, current, path);
    return {path, live, preimage: held[2], body, hash: hash(body)};
});
const pending = mkdtempSync(target + "-");
for (const {path, body} of updates) {
    const out = join(pending, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
}
const manifest = JSON.stringify(updates.map(({path, live, preimage, hash}) => [path, live, preimage, hash])) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest), paths: updates.length}));
