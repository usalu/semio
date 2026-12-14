import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfl-house-bcf-and-source-ear-preview");
const target = join(generated, "house-roof-inventory-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "d8aa534ad96c868cf5533c98cce3d457fba0e963e72103b52556135a1cd558f2"));
const desired = [
  [
    "zdd-roof-inventory",
    "55d3ded301237ecc86efef64254f06b42af0d8b4d3fbaabb36c9dcd582ff1a7a",
    "/🏗️ifc/🧰️writer/🦀️.rs",
    "e87505c82d51db4322438ec86db15eb01b12ae565aab299d9633a3b54142d71e",
    "zdc-ceiling-inventory",
    "b423f43c85d9ca3169fb42f4c38cc662cdf7f73b9bbd6a564551d18a5e78d78a"
  ],
  [
    "zdd-roof-inventory",
    "55d3ded301237ecc86efef64254f06b42af0d8b4d3fbaabb36c9dcd582ff1a7a",
    "/🧬️schema/📸️snapshot/🦀️.rs",
    "c4ec0515a54d444a8cc11f7fcb1a5b9577736bfca2685146341ff0d3d98d053a",
    "zdc-ceiling-inventory",
    "b423f43c85d9ca3169fb42f4c38cc662cdf7f73b9bbd6a564551d18a5e78d78a"
  ],
  [
    "zdd-roof-inventory",
    "55d3ded301237ecc86efef64254f06b42af0d8b4d3fbaabb36c9dcd582ff1a7a",
    "/🚪️io/📤️export/🏗️ifc/🦀️.rs",
    "5019f11f5087812ed06de44de47da03b9673af1484017fa050ad76acabf2b327",
    "zdc-ceiling-inventory",
    "b423f43c85d9ca3169fb42f4c38cc662cdf7f73b9bbd6a564551d18a5e78d78a"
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
