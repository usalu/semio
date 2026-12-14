import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zen-house-bcf-and-first-wall-functions");
const target = join(generated, "house-slab-rings-rebase");
const baseline = join(generated, "zco-house-bcf-topic-fields");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "033f6fc0806bd3d553f7eab7e19f91629e8341329de22b0082174d64f4bb8781"));
const common: Row[] = JSON.parse(verified(join(baseline, "inventory.json"), "7f75a79fe97f1b9eff6870248b57af31d82471ea88ffaaa1134195d1d50029f1"));
const desired = [
    ["ifc-slab-shape-hole", "767cf3a013526ed78456b0078d2a969efd27c47db639d0712b84566be2aed954", "/🚪️io/📤️export/🏗️ifc/🦀️.rs", "cdcd9dbe6f7bc57efa42e6441382a45401257539c6557a08aebcee0627ef7aa7"],
    ["ifc-slab-shape-arc-trim", "0a9179d4213f4d2fe30bb8f2524e63d8f45edaa18c6bdf463cd280ac472eb318", "/⬜️horizontal/🦀️.rs", "abb438e1a5bd856e482e03ffddb9bd10f7ea50686631911de35ac64f383dabf3"],
    ["ifc-slab-shape-outer-segments", "adff1af7c40595aca736f077dd683a15e56d06a3500470e4dd531d684b19af59", "/🧊️element-solids/⬜️slabs/🦀️.rs", "25696278c587918891302bbd90a61bcec9920cb691b4adc9d39ba52e76f631c9"],
    ["ifc-slab-closed-profile", "cfff21eff81f7be2f05ecfad8441cb6dcbd68a7524d7fd43a57896e4f771cf3f", "/🧰️writer/🦀️.rs", "20835b4681c6b87730574e25e58eee916ef36a4eadd339f4880c85c3978a4d9f"],
    ["ifc4-house-shape-hole-test", "f991be5fa8b986091284458578d7690c6af4ce0d9baa155c8f2d70f78a47b9c8", "/🔭️schema4/🦀️.rs", "0c64220f6e6f52a9b02eb640ed83786bc1754c63bcd12d3a63e2880795bc7929"],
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
const updates = desired.map(([stage, pin, suffix, ancestor]) => {
    const dir = join(generated, stage);
    const rows: Row[] = JSON.parse(verified(join(dir, "updates.json"), pin));
    const [branch] = rows.filter(([p]) => p.endsWith(suffix));
    if (!branch) throw Error("Missing geometry " + stage);
    const [path, live, , final] = branch;
    const held = inventory.find(([p]) => p === path);
    if (held?.[1] !== live) throw Error("Live base changed " + path);
    verified(path, live);
    const current = verified(join(full, "tree", path), held[2]);
    const staged = verified(join(dir, "tree", path), final);
    const before = held[2] === ancestor ? current : (() => {
        if (!common.some(([p, l, base]) => p === path && l === live && base === ancestor)) throw Error("Unbound shared ancestor " + path);
        return verified(join(baseline, "tree", path), ancestor);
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
