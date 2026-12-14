# Paid project-library donor

Private delta `ifc2x3-paid-library-donor-2249-delta` has manifest `8636ecdea10fc2f5f4b8eca7bde9b76d551f5890e21faa1458c6bc87c5aaf48d`, writer postimage `422c896da8f32b5bf74fd59db282ee358a08415b0a51221323af7305a125ad72`, and 2249 preimage `9a3f5365e3014cf817bed1842dd29cb0ddf2dcaa56ce7e1c09e2879251e34361`. Source hashes, bound read, units/context checks, authored project source, paid helper and graph/retirement anchors verified; rustfmt passed. It has not been typechecked or executed.

The active and retirement library donors now use one-item pages. The existing paid simple-donor slot helper becomes generic over the page's actual type; existing indexed property callers continue using it, and the static project-library caller uses the same reserve, append and paid loan path. Its constructor owns no allocated payload, so denied insertion does not discard an allocated object. Existing operation/generation/source-scoped cancellation close retires the page through the controlled list owner. No page address persists across turns.

The generic helper changes all existing simple donor call sites and must be reviewed and typechecked as a shared change. Full writer and bootstrap size, actual grant bounds, cancellation and graph parity are not demonstrated by this private candidate.
