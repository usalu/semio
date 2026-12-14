import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfm-house-bcf-roofs-and-source-ear-preview");
const target = join(generated, "house-slab-ear-complete-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string | null, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "58af2c98396497275f319e164b9f90908159def421ce6a13b684e903ef08778d"));
const desired = [
  [
    "ifc-holed-slab-ear-complete",
    "c5954608ef017449f9e885536d1e46f70cb8bd50759888e28d9ec763c97b2c25",
    "/🔺️triangulation/⏳️cursor/🦀️.rs",
    "b3602f75ef91a45b605248f4dbf66427cef10c3956cc0fdd4fa449db330600b7",
    "",
    ""
  ],
  [
    "ifc-holed-slab-ear-complete",
    "c5954608ef017449f9e885536d1e46f70cb8bd50759888e28d9ec763c97b2c25",
    "/🧊️element-solids/⬜️slabs/🦀️.rs",
    "cb29a3ccef23cbea98fcb754bf9e039de994bb2d7545989dd265410d87148839",
    "ifc-holed-slab-ear-preview",
    "f552ff0133aa6f3a1cb9f4566fb7a95a6e9f2e6954ddfdc879d46f1ff558d743"
  ],
  [
    "ifc-holed-slab-ear-complete-test",
    "5dea3dc35d61c18592bd00f6017ce9dfc2c114a2f52cfeb48c72090001663a22",
    "/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs",
    "d2f22caaf9f491f8130eca7b514b5f12b71d06e29ed29d85e809ff4c08fc4b03",
    "ifc-holed-slab-ear-preview-test",
    "4f99f8444095115bd95598ffd908315785ed91cd27aa2ae20620c07943e8c4c9"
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
    if (live === null) {
        if (existsSync(path)) throw Error("Live path appeared " + path);
    } else verified(path, live);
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
