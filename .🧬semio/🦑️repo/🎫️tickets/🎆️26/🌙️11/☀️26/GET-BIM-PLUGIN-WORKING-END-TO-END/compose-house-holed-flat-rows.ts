import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfa-house-bcf-and-authored-wall-type");
const target = join(generated, "house-holed-flat-rows-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "68a3c13a3b559dca220fd9722420b4c81d62d575787febdad75614e4bef69b37"));
const desired = [
  [
    "ifc-holed-slab-flat-rows",
    "56c0eb07e0ad742cd7c0a57c225ee4a06d098a29abaea3a460f759797b3c7654",
    "/🧊️element-solids/⬜️slabs/🦀️.rs",
    "a112489b6ffc6f2fba0ad3d6373b4b2611c333913147d060efa4e6f65fc1337f",
    "ifc-slab-shape-outer-segments",
    "adff1af7c40595aca736f077dd683a15e56d06a3500470e4dd531d684b19af59",
    [
      [
        "ifc-holed-slab-flatten",
        "c396b621c5e5a9367108360538e98a9fa775ae44cb799986af7cf256e0e5c0c3"
      ]
    ]
  ],
  [
    "ifc-holed-slab-flat-rows-test",
    "d1d8750730d815748a156eea87d29599ef94e148c377f81c822258777268f1c9",
    "/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs",
    "6b974b672a1084bbe72f7c1fea9838e80a1a35807e7400ec9f832d283f1671a2",
    "ifc-slab-edge-loan-current",
    "8b4c99a358ec9da1976bee2b939f30813b4c50fce6940cabce46a413954cd266",
    [
      [
        "ifc-slab-issued-hole-ring-test",
        "e62bbf9baa9c9071f6e69709e10529bdd218aa66edcc12b79696b632caca5cd9"
      ],
      [
        "ifc-slab-source-rings-test",
        "26c5b6464dc82778a53ae453c6c17363f301a1d78fa10436bb38513f9dc30959"
      ],
      [
        "ifc-holed-slab-flatten-test",
        "88850fc7d3fe92c5e856b18e3993c811d39c84b6d53fc17512ff4a787d98edcb"
      ]
    ]
  ]
] as const;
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
            if (overlap && path.endsWith("/🧊️element-solids/⬜️slabs/🦀️.rs") && a.start === 1076 && a.start === a.end && b.start === a.start && b.end === b.start
                && hash(a.lines.join("")) === "66fd6db453ef942661d85116b8f9227f658d23741de3629f6f910d3dfb53d3e7"
                && hash(b.lines.join("")) === "1ad978f62396a07b17dac5fc22006f599ecab14b351782940b6437994165880f") {
                b.lines.push(...a.lines);
                return false;
            }
            if (overlap) throw Error("Overlapping local changes " + path + " " + JSON.stringify([a.start, a.end, b.start, b.end]));
        }
        return true;
    });
    const combined = split(before);
    for (const {start, end, lines} of [...existing, ...additions].sort((a,b) => b.start - a.start)) combined.splice(start, end - start, ...lines);
    return combined.join("");
}
if (existsSync(target)) throw Error("Stage already exists");
const updates = desired.map(([stage, pin, suffix, ancestor, baseStage, basePin, lineage]) => {
    const dir = join(generated, stage);
    const rows: Row[] = JSON.parse(verified(join(dir, "updates.json"), pin));
    const [branch] = rows.filter(([p]) => p.endsWith(suffix));
    if (!branch) throw Error("Missing geometry " + stage);
    const [path, live, previous, final] = branch;
    let verifiedParent = ancestor;
    for (const [step, digest] of lineage) {
        const d = join(generated, step);
        const chainRows: Row[] = JSON.parse(verified(join(d, "updates.json"), digest));
        const match = chainRows.find(([p, l, base]) => p === path && l === live && base === verifiedParent);
        if (!match) throw Error("Extrusion lineage changed " + step);
        verifiedParent = match[3];
        verified(join(d, "tree", path), verifiedParent);
    }
    if (previous !== verifiedParent) throw Error("Extrusion predecessor changed " + path);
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
