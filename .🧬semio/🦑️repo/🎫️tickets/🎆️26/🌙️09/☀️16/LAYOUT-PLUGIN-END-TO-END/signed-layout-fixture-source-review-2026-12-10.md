# Signed Layout Fixture Source Review

Compared `🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🟦️.ts` against the current Layout mutation/model and socket handlers on 2026-12-10.

No concrete mismatch was established in this read-only pass. The `LayoutMutation` declaration orders `CreateLink` and `DeleteLink` at zero-based indices 14 and 15; `CreateLink::target` returns the link ID and its inverse is `DeleteLink { id }`. ImageLink's omitted artifact kind and reference have explicit value defaults and are omitted by canonical serialization when empty. The fixture's timestamp, actor and null observed cursor follow the existing CAD authenticated-root fixture, and it uses the peer's committed Commands frontier rather than the earlier welcome frontier when opening the original.

The original handler accepts the sequential first read and explicitly returns `OriginalClosed` on `OriginalCancel`; this tests one page followed by cancellation, not its automatic two-pass completion. Source inspection alone does not establish that the manually assembled binary payload is accepted by the current guest or that the isolated signed integration passes: the native test remains unrun due to the host disk admission floor.
