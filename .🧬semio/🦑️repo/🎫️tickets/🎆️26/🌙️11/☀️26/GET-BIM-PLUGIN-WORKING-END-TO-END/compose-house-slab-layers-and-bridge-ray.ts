import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, "zfd-house-bcf-and-triangulation-layout");
const target = join(generated, "house-slab-layers-and-bridge-ray-rebase");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
type Row = [string, string, string, string];
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), "fefadabc690fcdfe6c48da9d80150cf01153e058fddb62fc7eb0fa5ed73fb757"));
const desired = [
  [
    "ifc-holed-slab-bridge-ray",
    "053753fe3b14983cd71e47c909defaba387c04500f14be80d7793e5494450ac8",
    "/🧊️element-solids/⬜️slabs/🦀️.rs",
    "713422ae6fd11071c944f341c0f18c2eeffe824cdda68c7d940f07adef2494f5",
    "ifc-holed-slab-triangulation-layout",
    "8ea18202828a3cb4238ab2a72bfb4483e8f6c496456a3154935c9724439c6ef5"
  ],
  [
    "ifc-holed-slab-bridge-ray-test",
    "aba1b1086d1459a83f338e5fc675f971eb2d1c0585595b874a121307ee88be68",
    "/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs",
    "c7643d4593d076047721f1d6cad822f78e1a6057e641269b1e191f8da9f53908",
    "ifc-holed-slab-triangulation-layout-test",
    "84f916196174180cf4a4ac30aa29c80be42ba46f60e6182d200485c49ef861bf"
  ],
  [
    "zda-slab-layers",
    "7ed7b82c7e28d06dc8e2c414243f3d3c448d05fe2f7ae4ba80138e4e9d041af5",
    "/🏗️ifc/🧰️writer/🦀️.rs",
    "d3b1c40c5e4e113af690d93c11d729dc28b8b319dd7738ddd3bb4be46f80cc5d",
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99"
  ],
  [
    "zda-slab-layers",
    "7ed7b82c7e28d06dc8e2c414243f3d3c448d05fe2f7ae4ba80138e4e9d041af5",
    "/🧬️schema/📸️snapshot/🦀️.rs",
    "e999c42521282517eb18f8efd8913ca1e629f95f7331e4e9c3d8699ed61ddb4e",
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99"
  ],
  [
    "zda-slab-layers",
    "7ed7b82c7e28d06dc8e2c414243f3d3c448d05fe2f7ae4ba80138e4e9d041af5",
    "/🚪️io/📤️export/🏗️ifc/🦀️.rs",
    "4a420cde93dfae6a02123d7f0ea184b1a650db1d657d3f585d9d24c4849053f3",
    "zcz-slab-type",
    "49855d7a05f64384a1cceb1619a9cef0d4147d1e3e8f403f4c06aaf8abdb0e99"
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
