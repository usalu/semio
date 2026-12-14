import {createHash} from "node:crypto";
import {diffLines} from "diff";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

type Row = [string, string | null, string, string];
type Stage = [string, string];
type PathChain = {suffix: string; predecessor: Stage | null; successors: Stage[]};
type Hunk = {start: number; end: number; lines: string[]};
const [baseStage, basePin, targetStage, description] = Bun.argv.slice(2);
const inspect = targetStage === "--inspect";
const validStage = (name: string) => /^[a-z][a-z0-9-]*$/.test(name);
const validPin = (pin: string) => /^[a-f0-9]{64}$/.test(pin);
if (!validStage(baseStage) || !validPin(basePin) || (!inspect && !validStage(targetStage)) || !description) throw Error("Expected base stage, base inventory SHA-256, target stage or --inspect, and path chains");
const generated = join(import.meta.dir, "🗑️generated");
const full = join(generated, baseStage);
const target = join(generated, targetStage);
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (!validPin(digest) || hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
function rowsFor([stage, pin]: Stage): {directory: string; rows: Row[]} {
    if (!validStage(stage) || !validPin(pin)) throw Error("Invalid branch pin " + stage);
    const directory = join(generated, stage);
    return {directory, rows: JSON.parse(verified(join(directory, "updates.json"), pin))};
}
function select(rows: Row[], suffix: string): Row {
    const matches = rows.filter(([p]) => p.endsWith(suffix));
    if (matches.length !== 1) throw Error("Ambiguous staged path " + suffix);
    const [path] = matches[0];
    if (path.includes("\\") || path.split("/").some(part => !part || part === "." || part === "..")) throw Error("Invalid repository-relative path " + path);
    return matches[0];
}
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
const inventory: Row[] = JSON.parse(verified(join(full, "inventory.json"), basePin));
const chains: PathChain[] = JSON.parse(description);
if (!Array.isArray(chains) || chains.length === 0 || (!inspect && existsSync(target))) throw Error("Unexpected patch target state");
const updates = chains.map(({suffix, predecessor, successors}) => {
    if (!successors.length) throw Error("Empty path chain " + suffix);
    const matching = inventory.filter(([path]) => path.endsWith(suffix));
    if (matching.length > 1 || (matching.length === 0 && predecessor !== null)) throw Error("Unbound path chain " + suffix);
    const liveBranch = predecessor === null ? select(rowsFor(successors[0]).rows, suffix) : null;
    const [path, live, preimage] = matching[0] ?? liveBranch!;
    if (live === null) {
        if (existsSync(path)) throw Error("Live path appeared " + path);
    } else verified(path, live);
    let ancestor: string;
    let before: string;
    let current: string;
    if (predecessor === null) {
        if (live === null || !liveBranch || liveBranch[0] !== path || liveBranch[1] !== live || liveBranch[2] !== live) throw Error("Missing byte-pinned live ancestor " + path);
        ancestor = live;
        before = verified(path, live);
        current = matching.length ? verified(join(full, "tree", path), preimage) : before;
    } else {
        const first = rowsFor(predecessor);
        const [origin, originalLive, , base] = select(first.rows, suffix);
        if (origin !== path || originalLive !== live) throw Error("Unbound shared ancestor " + path);
        ancestor = base;
        before = verified(join(first.directory, "tree", path), ancestor);
        current = verified(join(full, "tree", path), preimage);
    }
    let branch = before, previous = ancestor;
    for (const successor of successors) {
        const next = rowsFor(successor);
        const [candidate, candidateLive, candidateBefore, candidateAfter] = select(next.rows, suffix);
        if (candidate !== path || candidateLive !== live || candidateBefore !== previous) throw Error("Split patch ancestry " + path);
        branch = verified(join(next.directory, "tree", path), candidateAfter);
        previous = candidateAfter;
    }
    const body = merge(before, branch, current, path);
    return {path, live, preimage, body, digest: hash(body)};
});
if (new Set(updates.map(update => update.path)).size !== updates.length) throw Error("Duplicate path chains");
const manifest = JSON.stringify(updates.map(({path, live, preimage, digest}) => [path, live, preimage, digest])) + "\n";
if (!inspect) {
    const pending = mkdtempSync(target + "-");
    for (const {path, body} of updates) {
        const destination = join(pending, "tree", path);
        mkdirSync(dirname(destination), {recursive: true});
        writeFileSync(destination, body);
    }
    writeFileSync(join(pending, "updates.json"), manifest);
    renameSync(pending, target);
}
console.log(JSON.stringify({manifest: hash(manifest), paths: updates.length}));
