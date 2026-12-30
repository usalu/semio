# Archive wire overlay

`🐍️archive-wire-overlay-1226.py LIVE PIN [--apply]` defaults to a read-only check. Its dry run against the live tree and `~/.rb/pg` validated eight targets. It checks full-file SHA-256 baselines and reviewed output before any write, accepts its own output on rerun, and refuses unexpected divergence. No source was applied and no build was started.

The overlay includes exact-u64 status and command types, command and frame codecs, archive-load host, the `finishAdmitted` transfer and client methods, folder-load codec leaf, and framework wire-contracts facet. The two method insertions preserve every other pinned byte, including archive telemetry. The remaining five existing files are replaced only after their pinned baselines and reviewed live content match; the new leaf must be absent or identical.

Excluded live differences: `readSnapshotPack` and its wrapper, archive-read cancellation and progress, and channel version 27. Renderer and actor changes are owned separately. This check proves the overlay matches its reviewed inputs; it is not a compilation or runtime test. Actual repeated application was not run because the pinned workspace was to remain untouched.
