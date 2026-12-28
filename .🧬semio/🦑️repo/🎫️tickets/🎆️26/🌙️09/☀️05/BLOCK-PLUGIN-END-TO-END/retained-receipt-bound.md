# Retained Original receipt boundary

Direct successful Original completions now enforce the same frame-length ceiling as chunk accumulation. An over-limit vector stays in the donor while a receipt-capacity fault resolves the worker; an exact-limit vector transfers its allocation unchanged. The retained fixture specifies the framing overhead and exercises both boundaries using the JSON fixture through serde_json.

The retained receiving response keeps any refused donor in request_result, transfers it into ControlledRetirement, and closes that owner before release_document_original removes the slot. The receiver separately requires funded closure. The cap bounds payload length, not an arbitrary Vec allocation's capacity; retained retirement quotes the actual allocation.

A narrower per-request bound can be stored in OriginalSlot and checked by both append_chunk and accept, but a Read length alone is not yet a safe bound for every response: framing and operation-specific encodings need an explicit contract. No public root authority was added.

Validation: the exact extracted accept method passed two Rust tests using the repository light tool route and minimal registry stubs (exact/oversized custody and partial/overflow handling). The full host integration test was requested but tooling freshness admission waited on capacity (blocker g1-m16-1175); the queued call was stopped without a native integration result.

The mounted Original authority is qualified by tool registration, instance, document, revision, operation and worker generation. Its session validates page owner, offset and requested length and reconciles its remote owner before handoff. A future scoped tree reader should derive its initial root from this verified document context and request child hashes only after authenticating the parent node, while retaining the same operation and cancellation binding; an API accepting caller-chosen roots would bypass that boundary.

The existing wire contract gives page frames a 19-byte header, pending frames 25 bytes and opened frames 49 bytes. A Pull can return Pending, after which the implementation issues a generic Poll that can deliver the eventual page. Thus narrowing just the immediate Read slot is incomplete: the outstanding operation's expected extent must follow its owner through Poll before a per-request cap safely covers both routes.
