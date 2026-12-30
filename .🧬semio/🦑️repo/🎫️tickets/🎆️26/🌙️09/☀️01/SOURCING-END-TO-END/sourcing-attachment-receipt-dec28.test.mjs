import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { test } from "node:test";

const fixture = JSON.parse(read("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📎️attachment/🧪️tests/🔬️unit/receipt.json", "utf8"));
test("picked attachments accept only an exact canonical device media address within the invocation bound", () => {
    for (const { sha256, uri, accept, name } of fixture.cases) {
        assert.equal(/^[0-9a-f]{64}$/u.test(sha256) && uri === `blob:${sha256}`, accept, name);
    }
    const parser = read("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📎️attachment/🦀️.rs", "utf8");
    assert.ok(parser.includes(`MAXIMUM_PICKED_DESCRIPTOR_BYTES: usize = ${fixture.maximumMetadataBytes}`));
    assert.ok(parser.includes("payload.len() > MAXIMUM_PICKED_DESCRIPTOR_BYTES"));
    assert.doesNotMatch(parser, /is_ascii_hexdigit\(\)/);
});
