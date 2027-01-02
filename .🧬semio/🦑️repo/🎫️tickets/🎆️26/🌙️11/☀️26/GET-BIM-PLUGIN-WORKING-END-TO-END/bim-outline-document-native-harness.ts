import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import fixture from "./bim-outline-document-authority.vectors.json";

const root = join(import.meta.dirname, "🗑️generated", "outline-document-authority");
const review = JSON.parse(readFileSync(join(root, "review.json"), "utf8"));
const row = review.changes.find(({ path }: { path: string }) => path.endsWith("🌳️canvas-outline/🦀️.rs"));
assert.ok(row);
const bytes = readFileSync(join(root, row.after));
assert.equal(Bun.SHA256.hash(bytes, "hex"), row.after);
const source = bytes.toString("utf8");
const start = source.indexOf("pub fn outline_anchor");
const end = source.indexOf("#[cfg(test)]", start);
assert.ok(start >= 0 && end > start);
const body = source.slice(start, end);

const rows = fixture.cases.map(vector => {
    const surface = vector.surface ?? fixture.surface;
    const generation = vector.generation ?? fixture.generation;
    const epoch = vector.epoch ?? fixture.epoch;
    const tail = vector.revisionTail ?? fixture.revisionTail;
    const revision = "00".repeat(31) + tail.toString(16).padStart(2, "0");
    const address = surface + (vector.encoding === "no-view-separator" ? "" : ":" + fixture.view);
    const encodedRevision = vector.encoding === "omit-revision" ? "" :
        vector.encoding === "uppercase-revision" ? revision.toUpperCase() : revision;
    const encodedGeneration = vector.encoding === "no-generation" ? "" :
        (vector.encoding === "short-generation" ? generation.slice(1) : generation) + ".";
    const anchor = address + ":" + encodedRevision + "@" + encodedGeneration + epoch;
    const expectedGeneration = vector.currentGeneration ?? fixture.generation;
    return `(${JSON.stringify(vector.name)}, ${JSON.stringify(anchor)}, ${JSON.stringify(surface)}, ${tail}u8, 0x${generation}u64, ${JSON.stringify(epoch)}, 0x${expectedGeneration}u64, ${vector.expected}, ${!vector.encoding})`;
});

writeFileSync(join(root, "authority-native.rs"), `use std::fmt::Write;
${body}
#[test]
fn current_document_frontier() {
    let rows = [${rows.join(",\n")}];
    let mut revision = [0; 32];
    revision[31] = ${fixture.revisionTail};
    for (name, anchor, surface, tail, generation, epoch, current_generation, expected, canonical) in rows {
        if canonical {
            let mut captured = [0; 32];
            captured[31] = tail;
            assert_eq!(outline_presentation_anchor(surface, ${JSON.stringify(fixture.view)}, captured, generation, epoch), anchor, "{name}");
        }
        assert_eq!(outline_presentation_is_current(anchor, ${JSON.stringify(fixture.surface)}, revision, current_generation, ${JSON.stringify(fixture.epoch)}), expected, "{name}");
    }
}
`);
