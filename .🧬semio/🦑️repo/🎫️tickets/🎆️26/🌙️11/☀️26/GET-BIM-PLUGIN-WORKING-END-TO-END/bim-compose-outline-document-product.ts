import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { composeBimProductRowV1, type ProductRow } from "./bim-successor-product-compose.ts";

const root = join(import.meta.dirname, "🗑️generated");
const source = join(root, "schedule-outline-product");
const extension = join(root, "outline-document-authority");
const output = join(root, "schedule-outline-document-product");
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const schema = "semio.bim.source-layer-review/v1";
function reviewed(folder: string, pin: string) {
    const bytes = readFileSync(join(folder, "review.json"));
    assert.equal(sha(bytes), pin);
    const manifest = JSON.parse(bytes.toString()) as { schema: string; changes: ProductRow[] };
    assert.equal(manifest.schema, schema);
    const changes = new Map(manifest.changes.map(row => [row.path, row]));
    assert.equal(changes.size, manifest.changes.length);
    return changes;
}

const previous = reviewed(source, "02325be3bdd09695fa2f65878aa6bf7fb6a4d969d34f84c8a56c710891dad749");
const next = reviewed(extension, "99be9952d170c723b8a26b3974c426067e327a4cfa0eddd2b56f39a3b416539b");
const paths = [...new Set([...previous.keys(), ...next.keys()])].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
const changes: ProductRow[] = [];
const objects = new Map<string, Buffer>();
for (const path of paths) {
    const incoming = next.get(path);
    const row = composeBimProductRowV1(previous.get(path), incoming);
    assert.ok(row);
    const bytes = readFileSync(join(incoming ? extension : source, row.after));
    assert.equal(sha(bytes), row.after, path);
    changes.push(row);
    objects.set(row.after, bytes);
}
assert.equal(changes.length, 144);
mkdirSync(output);
for (const [hash, bytes] of objects) writeFileSync(join(output, hash), bytes, { flag: "wx" });
const receipt = Buffer.from(JSON.stringify({ schema, changes }, null, 2) + "\n");
writeFileSync(join(output, "review.json"), receipt, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(receipt), files: changes.length }));
