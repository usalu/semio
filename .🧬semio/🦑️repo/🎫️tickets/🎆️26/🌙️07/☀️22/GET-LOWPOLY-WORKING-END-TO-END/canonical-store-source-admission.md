# Canonical Store source admission

Canonical release run `20261229T120416146Z-63468-3r0lff` failed in the authenticated source cut `2b335379861d` on `replay_large_source`. The live `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🦀️.rs` explicitly mounts `replay-large-source.rs`, `replay-source.rs`, and `replay-ordinary.rs`; all three are absent from its directory. The older Lowpoly stage does not contain those declarations. The current Store test references `ReplayLargeFrameSource`, so removing the declarations would discard active work rather than repair its provenance.

The independent Store audit in `COMPOSABLE-STDIO-PLUGINS-AND-LIVE-PLUGIN-MANAGEMENT/store-replay-missing-source-audit.md` records the same missing mounts and a missing lifted replay probe. The glTF release verification records two unsuccessful fleet reads for the unpublished implementations and a fresh closure check that still failed. These findings do not establish snapshot corruption or provide authentic replacement source.

The sealed cut cannot become complete by retrying it. Await the Store owners' coherent source, verify both production source closures, and capture a fresh authenticated cut. No Store or staged source was changed in this investigation.
