# Fleet Chunk Stream Neutral Vectors

The maintained checkout-test stream corpus `🧪️tests/🌊️stream/🔣️.json` has a closed outer schema and an independent Python incremental UTF-8 oracle. Each array position is the requested cache index; a frame is a chunk JSON object or a `raw` malformed JSON payload. `rest` is the final base64 output remainder. Expected streamed text, final decoded remainder and consumed bytes are independently asserted.

The focused Bun test encodes actual ActionResult protobuf frames and exercises the retained follower. Cases cover split UTF-8, continuation in the final remainder, last-piece termination, duplicate index, wrong byte offset, wrong nonce, malformed JSON, extra fields and invalid base64. This is a local stream contract test, not remote fleet execution. It does not assert origin pinning, which the retained follower does not implement.

Run through the ticket recovery repo: `repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts' -t 'neutral checkout output stream'`.

The 14 vectors also cover a leading BOM split across pieces, malformed UTF-8 both in streamed bytes and across the final remainder, unpadded base64, and the ignored single-character base64 tail. Python uses its independent incremental UTF-8 decoder and models the observed base64 tail rules. The focused run passed: one test, 17 assertions, 37 unrelated tests filtered; Ajv validated the corpus schema.

## Private dispatch route

The managed installation trampoline selects the active frontend independent of arguments and hands it the original argument list. The frontend recognizes any initial private long option except declared public global options. Therefore `--native-fleet-output-stream` reaches `dispatch_private_worker`, then `fleet::run_reader`, and the stream actor handles exactly that one-argument form. A maintained neutral private-worker selection vector records this flag; the independent predicate check passed. The actor is new source and this source-level audit alone does not establish an integrated executable proof.
