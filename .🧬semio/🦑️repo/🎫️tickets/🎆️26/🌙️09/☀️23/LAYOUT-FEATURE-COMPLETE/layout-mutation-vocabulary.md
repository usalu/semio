# Layout mutation compiler boundary investigation

The reported library ceiling remains the motivation for partitioning expensive mutation work. A candidate moved the persisted mutation enum and codecs to a separate vocabulary crate. The source and TOML comparison found all 65 unchanged tags and all four updated lock records in `20261228T100139364Z-80877-4d96iz`. Those checks only covered dependency and tag structure.

The runtime already implements the shared `RetainedMutation<LayoutSnapshot>` trait for `LayoutMutation`. Relocating the enum would make both the type and the trait foreign to that implementation. The candidate changed neither ownership of the trait nor the design of the preparation type. Its workspace, source and four lock edits were withdrawn in `20261228T100355263Z-86843-iqhmkb`. The sealed `4cacfb593505…` release was independent of these temporary edits.

A workable partition must keep the enum and that implementation in the same crate. Existing Layout decision and field crates already accept typed borrowed views. Moving more preparation work through those same interfaces is a candidate once the reduced build provides a fresh compiler peak.

A live source scan also found five independently authored group tests still calling the removed test-only JSON bridge. They now read the shared fixture with a test-local helper and the canonical JSON codec. The helper is separate from application compilation. The previous tracked scan missed these tests.
