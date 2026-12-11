import assert from "node:assert/strict";
import { requireDisposableDocument } from "./signed-drawing-disposable.mjs";
for (const value of [undefined, "", "other"]) assert.throws(() => requireDisposableDocument({ SEMIO_SIGNED_DOCUMENT_ID:"doc", SEMIO_SIGNED_DISPOSABLE_DOCUMENT_ID:value }));
assert.throws(() => requireDisposableDocument({ SEMIO_SIGNED_DISPOSABLE_DOCUMENT_ID:"doc" }));
assert.equal(requireDisposableDocument({ SEMIO_SIGNED_DOCUMENT_ID:"doc", SEMIO_SIGNED_DISPOSABLE_DOCUMENT_ID:"doc" }), "doc");
