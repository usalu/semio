import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export type ProductRow = {
    path: string;
    stage: "guest" | "host";
    before: string | null;
    after: string;
    source: "object";
};

/** 🧩 Composes two consecutive transitions for one path and stage owner. */
export function composeBimProductRowV1(selected?: ProductRow, draft?: ProductRow): ProductRow | undefined {
    if (!selected || !draft) return selected ?? draft;
    assert.ok(selected.path === draft.path && selected.stage === draft.stage && selected.after === draft.before,
        "Product draft does not follow the reviewed transition at " + draft.path);
    if (selected.before === draft.after) return undefined;
    return { ...draft, before: selected.before };
}

const hash = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const digest = /^[a-f0-9]{64}$/u;
const schema = "semio.bim.source-layer-review/v1";

function pinned(path: string, pin: string) {
    const bytes = readFileSync(path);
    assert.equal(hash(bytes), pin, path);
    return bytes;
}

function review(path: string, pin: string) {
    const value = JSON.parse(pinned(path, pin).toString()) as { schema: string; changes: ProductRow[]; dependencyMode?: string };
    assert.ok(value.schema === schema && value.dependencyMode === undefined);
    const rows = new Map<string, ProductRow>();
    for (const row of value.changes) {
        assert.ok(!rows.has(row.path) && row.path.split("/").every(part => part && part !== "." && part !== ".." && !part.includes("\\")));
        assert.ok(row.source === "object" && (row.stage === "guest" || row.stage === "host"));
        assert.ok(digest.test(row.after) && (row.before === null || digest.test(row.before)));
        rows.set(row.path, row);
    }
    return rows;
}

if (import.meta.main) {
    const generated = join(import.meta.dirname, "🗑️generated");
    const draftRoot = join(generated, "schedule-outline-draft");
    const selected = review(join(generated, "bim-release-review-r09.json"), "66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a");
    const draft = review(join(draftRoot, "review.json"), "3e0a837e7079a2a37ce6f473c5b1f68afea403937e68f0147cc85b0846f5ec75");
    const tooling = review(join(import.meta.dirname, "bim-tooling-projection-layer-review.json"), "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b");
    const paths = [...new Set([...selected.keys(), ...draft.keys()])].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
    const changes: ProductRow[] = [];
    const objects = new Map<string, Buffer>();
    let shared = 0;
    for (const path of paths) {
        assert.ok(!tooling.has(path), "Tooling layer overlaps the successor product review at " + path);
        const previous = selected.get(path);
        const incoming = draft.get(path);
        if (previous && incoming) shared++;
        const row = composeBimProductRowV1(previous, incoming);
        if (row === undefined) continue;
        const directory = incoming ? draftRoot : join(generated, "sheet-objects");
        objects.set(row.after, pinned(join(directory, row.after), row.after));
        changes.push(row);
    }
    assert.equal(shared, 16);
    assert.equal(changes.length, 143);
    const output = join(generated, "schedule-outline-product");
    const bytes = Buffer.from(JSON.stringify({ schema, changes }, null, 2) + "\n");
    mkdirSync(output);
    for (const [pin, object] of objects) writeFileSync(join(output, pin), object, { flag: "wx" });
    writeFileSync(join(output, "review.json"), bytes, { flag: "wx" });
    console.log(JSON.stringify({ files: changes.length, shared, pin: hash(bytes) }));
}
