import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfb-house-bcf-and-holed-flat-rows");
const target = join(generated, "house-slab-type-and-ring-layout-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "023fb95a7451fa13c64921c029e150abd2336055b6d4d8476d61fd4baccbc8e1"));
const desired = [
  [
    "ifc-holed-slab-ring-layout",
    "b8f7de5a280aba7595fa9a198a2ced657043e9ce9a39f23de5361c2b117c1305",
    "/🧊️element-solids/⬜️slabs/🦀️.rs",
    "afe15b1c85513c8240627ba1f6c6ee3b9f392a0b6e3391ce97e9d4f4e266b894",
    "ifc-holed-slab-flat-rows",
    "56c0eb07e0ad742cd7c0a57c225ee4a06d098a29abaea3a460f759797b3c7654"
  ],
  [
    "ifc-holed-slab-ring-layout-test",
    "0e5d0414b2c237414ba2f9a126dd8908fa63ddf2576096f2d8dd8c393645ac81",
    "/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs",
    "8f15fc9deff4a68effdd13397f406ff83a5d6b75be0f4a201a0fc55917c6cd98",
    "ifc-holed-slab-flat-rows-test",
    "d1d8750730d815748a156eea87d29599ef94e148c377f81c822258777268f1c9"
  ],
  [
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99",
    "/🏗️ifc/🧰️writer/🦀️.rs",
    "f5036d5abd0931628f94220e497a07f20a82ec2bc4ca3427c4807606f82d86fa",
    "zcy-wall-extra-type",
    "a29fe2af248be5ffbfc5764f56da48e648a7304a4d4d291edde0c848efb0dde1"
  ],
  [
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99",
    "/🧬️schema/📸️snapshot/🦀️.rs",
    "6c119ecd46ceb32d77c3a1bec5f5e53505f01a0e1421531fffbaef7850d2064d",
    "zcx-wall-extra-set",
    "c2c8e6d8983470257ef4fd6f6619f36a9c28fe6981c505967b9ebf4a80f1ed68"
  ],
  [
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99",
    "/🚪️io/📤️export/🏗️ifc/🦀️.rs",
    "95169c3ecfed0ba6cf45e29ffd1c911cf75819ef8d5b662cca0a4eed28a99e2a",
    "zcx-wall-extra-set",
    "c2c8e6d8983470257ef4fd6f6619f36a9c28fe6981c505967b9ebf4a80f1ed68"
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
