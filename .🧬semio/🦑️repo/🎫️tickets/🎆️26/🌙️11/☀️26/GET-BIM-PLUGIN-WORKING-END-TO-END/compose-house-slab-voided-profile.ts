import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zer-house-bcf-and-first-wall-type");
const target = join(generated, "house-slab-voided-profile-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "9f9955d648e2a55e3b737201b5387a65cf386b606fc33320e86f53f8df4623bd"));
const desired = [
  [
    "ifc-slab-shape-voided-profile",
    "f7593830912ea420d361b7605e98248392d18bb879d9708db8e83a531cbea9db",
    "/🚪️io/📤️export/🏗️ifc/🦀️.rs",
    "a446536cf6907c3a63ecf5f841bd81716894e1278a95ef43985a3b965d3f122d",
    "ifc-slab-shape-hole",
    "767cf3a013526ed78456b0078d2a969efd27c47db639d0712b84566be2aed954"
  ],
  [
    "ifc-slab-shape-voided-profile",
    "f7593830912ea420d361b7605e98248392d18bb879d9708db8e83a531cbea9db",
    "/⬜️horizontal/🦀️.rs",
    "e7b0b344e8597f6d92ada41dafa3436227e81db2499897eef264dda73c592dea",
    "ifc-slab-shape-arc-trim",
    "0a9179d4213f4d2fe30bb8f2524e63d8f45edaa18c6bdf463cd280ac472eb318"
  ],
  [
    "ifc-slab-shape-voided-profile",
    "f7593830912ea420d361b7605e98248392d18bb879d9708db8e83a531cbea9db",
    "/🧰️writer/🦀️.rs",
    "1f5141a802c23455095beece745edf50278e84f136e25bd505f4be5509833e7a",
    "ifc-slab-closed-profile",
    "cfff21eff81f7be2f05ecfad8441cb6dcbd68a7524d7fd43a57896e4f771cf3f"
  ],
  [
    "ifc4-house-shape-voided-profile-test",
    "621019d20068ea285152cc23163e6ef36fdfd20075053979bc9e4dd64506e3ee",
    "/🔭️schema4/🦀️.rs",
    "ef7986127da37447fdb9dea3191e032d8e95bfe09dba07999c71f07fc5c1f5a2",
    "ifc4-house-shape-hole-test",
    "f991be5fa8b986091284458578d7690c6af4ce0d9baa155c8f2d70f78a47b9c8"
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
