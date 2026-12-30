import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { test } from "node:test";

const preparation = read("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗄️artifact-store-preparation/🦀️.rs", "utf8");

test("cold publication quotes the owned stock backing and honors the existing document limit", () => {
    assert.ok(preparation.includes("stock_backing_bytes(row)"));
    assert.ok(preparation.includes("object.geometry.as_deref()"));
    assert.ok(preparation.includes("object.values.iter()"));
    assert.ok(preparation.includes("object.representations.iter().map(representation_backing_bytes)"));
    assert.ok(preparation.includes("object.images.iter()"));
    assert.ok(preparation.includes("media.uri.capacity()"));
    assert.ok(preparation.includes("image.caption.capacity()"));
    assert.ok(preparation.includes("vector_backing_bytes(positions)"));
    assert.ok(preparation.includes("vector_backing_bytes(&document.stock_extra)"));
    assert.ok(preparation.includes("bytes > SOURCING_CURATION_DOCUMENT_MAXIMUM_BYTES"));
});
