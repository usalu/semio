import assert from "node:assert/strict";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { applyPatch, createPatch } from "diff";
import Parser from "web-tree-sitter";
import { successorSourceLayers } from "./bim-release-successor.ts";

type Row = { path: string; stage: "guest" | "host"; before: string | null; after: string; source: "object" };
type Review = { schema: string; changes: Row[] };
type Change = { row: Row; bytes: Buffer };

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const reviewSchema = "semio.bim.source-layer-review/v1";
const hash = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const r09Review = "66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a";
const basePin = "406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d";
const scheduleLayer = ["bim-schedule-final-draft-review.json", "b16e2f0c49fcd09285290fe3bb9b7fc4d5c01f96c71de0d82141b13c23dbca3c"] as const;
const outlineLayers = [
    ["bim-outline-config-read-guard.json", "bc49dc5c9c5e58914cbc78e0ab93fbe5a0097b5ce2f9b2247809c30b9987c853"],
    ["bim-outline-presentation-lifecycle-v2.json", "6a14c4e52a1da40a6cb71b7e2cca42e977ceb35acb0b7c2f7b8e14705b83e356"],
    ["bim-outline-config-epoch.json", "ce7bfe4c89aec1e1ca1c7f12419a29bf88687c4386f2900faaa2c871538bb34f"],
    ["bim-outline-preview-epoch-v3.json", "c25e11fcf38e481103cca205bd6126c540b08c53109647650db32175e9d296f4"],
] as const;

function pinned(path: string, pin: string) {
    const bytes = readFileSync(path);
    assert.equal(hash(bytes), pin, path);
    return bytes;
}

function review(path: string, pin: string) {
    const result = JSON.parse(pinned(path, pin).toString()) as Review;
    assert.equal(result.schema, reviewSchema);
    const unique = new Set<string>();
    for (const { path, stage, before, after } of result.changes) {
        assert.ok(!unique.has(path) && !path.includes("\\") && path.split("/").every(segment => segment && segment !== "." && segment !== ".."));
        assert.ok(stage === "guest" || stage === "host");
        assert.ok(/^[a-f0-9]{64}$/u.test(after) && (before === null || /^[a-f0-9]{64}$/u.test(before)));
        unique.add(path);
    }
    return result;
}

const base = JSON.parse(pinned(join(generated, "bim-candidate-source.json"), basePin).toString());
const selected = new Map<string, string>();
for (const layer of successorSourceLayers(ticket, r09Review)) {
    const path = layer.output.endsWith("bim-candidate-source-outline.json") ?
        join(generated, "bim-release-review-r09.json") : layer.review;
    for (const row of review(path, layer.reviewPin).changes) selected.set(row.path, row.after);
}

function preimage(path: string) {
    if (selected.has(path)) return selected.get(path)!;
    try {
        return hash(readFileSync(join(base.root, path)));
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
    }
}

function branch(layers: readonly (readonly [string, string])[], objects: string) {
    const changes = new Map<string, Change>();
    for (const [file, pin] of layers) {
        for (const row of review(join(generated, file), pin).changes) {
            const previous = changes.get(row.path);
            assert.equal(row.source, "object", row.path);
            assert.equal(row.before, previous?.row.after ?? preimage(row.path), row.path);
            if (previous) assert.equal(previous.row.stage, row.stage, row.path);
            changes.set(row.path, {
                row: { ...row, before: previous ? previous.row.before : row.before },
                bytes: pinned(join(generated, objects, row.after), row.after),
            });
        }
    }
    return changes;
}

const schedule = branch([scheduleLayer], "schedule-final-draft-objects");
const outline = branch(outlineLayers, "sheet-objects");
const overlaps = [...outline].filter(([path]) => schedule.has(path));
assert.equal(overlaps.length, 1);
const [[path, incoming]] = overlaps;
const existing = schedule.get(path)!;
assert.ok(path.endsWith("/🖥️play-app/🦀️.rs") && incoming.row.before && incoming.row.before === existing.row.before);
const prior = pinned(join(generated, "sheet-objects", incoming.row.before), incoming.row.before).toString();
const scheduleSource = existing.bytes.toString();
const outlineSource = incoming.bytes.toString();
const outlineOnSchedule = applyPatch(scheduleSource, createPatch(path, prior, outlineSource), { fuzzFactor: 0 });
const scheduleOnOutline = applyPatch(outlineSource, createPatch(path, prior, scheduleSource), { fuzzFactor: 0 });
assert.ok(typeof outlineOnSchedule === "string" && outlineOnSchedule === scheduleOnOutline, "Conflicting source composition");

const gitRun = "20270101T050723829Z-6460-dj9gd1";
const gitDirectory = join(process.cwd(), ".cache", "f", "runs", gitRun);
const git = JSON.parse(readFileSync(join(gitDirectory, "run.json"), "utf8"));
assert.ok(git.id === gitRun && git.state === "finished" && git.exitCode === 0 && git.command.includes("git -- merge-file --stdout"));
assert.equal(outlineOnSchedule, readFileSync(join(gitDirectory, "output.log"), "utf8"));

await Parser.init();
const rust = new Parser();
rust.setLanguage(await Parser.Language.load(resolve("node_modules", "tree-sitter-wasms", "out", "tree-sitter-rust.wasm")));
for (const source of [prior, scheduleSource, outlineSource, outlineOnSchedule]) {
    const tree = rust.parse(source);
    assert.ok(tree && !tree.rootNode.hasError(), "Rust syntax check failed");
    tree.delete();
}

const merged = Buffer.from(outlineOnSchedule);
const combined = new Map([...schedule, ...outline]);
combined.set(path, { row: { ...incoming.row, after: hash(merged) }, bytes: merged });
const changes = [...combined.values()].sort((a, b) => Buffer.compare(Buffer.from(a.row.path), Buffer.from(b.row.path)));
assert.equal(changes.length, 59);
const bytes = Buffer.from(JSON.stringify({ schema: reviewSchema, changes: changes.map(change => change.row) }, null, 2) + "\n");
const directory = join(generated, "schedule-outline-draft");
mkdirSync(directory);
for (const change of changes) writeFileSync(join(directory, change.row.after), change.bytes);
writeFileSync(join(directory, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ files: changes.length, pin: hash(bytes), overlap: path, merged: hash(merged), gitRun }));
