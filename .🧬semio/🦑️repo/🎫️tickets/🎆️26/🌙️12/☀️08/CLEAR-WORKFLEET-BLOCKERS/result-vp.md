# Lane VP result (12/10): verify the unverified

## Done / Verified-by
| Lane | Item | Result |
|---|---|---|
| TC | `-p semio-framework-repo-fleet-status` | 3 of 3 pass |
| CJ | capacity-decision, run-admission (29), run-request (18), host-capacity-tests (16), repo-cargo-growth (14) | all pass |
| CJ | peer drift: `unitPeakMegabytes` fixture, notice waiting-line parity | already aligned by peers; both pass in Rust, no edit |
| CJ | TS `cargo-grant` 24/24, `blockers` 4/4 (storedWorlds passes) | pass |
| WM | membership 13/13, ownership 6/6 | pass |
| WM | live-tree suite | 19 pass, 1 fail: image-not-mounted writer guard in the snapshot checkout (infrastructure) |
| DB | nothing open | not re-run |
Details are in the "Verified 12/10" section of each source result file.

## Edit made
`🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets/🏗️build-surface.json`: six `serve` rows added to `excluded`, because the `repo-mcp` build script refused RD's new `serve` catalogue rows and that blocked every crate depending on it (repo-cli). Made before the 05:00 freeze. RD may choose to expose them instead.

## After INSTALL LANDED 05:57
| Lane | Item | Result |
|---|---|---|
| FE | `-p semio-framework-repo-cli event_daemons` | 2 of 2 pass |
| DF | image-shards 23/23, shard-growth 8/8 | pass after four test-input fixes (stale answers.json, shards.json Protocol copy, obsolete vector, partition test), see result-disk-df.md |
| DF | parked patch | already in the tree, not reapplied |
| CJ | TS hold-and-wait 17/17, leaked-images (image-cap sweep) 5/5 | pass |
| CJ | `semio-plugin-tests-05-4` | builds, 0 test functions (scenario covered by cargo-grant tests) |
| WM | `repo verify cargo-members` | NOT run: installed generation's pinned tool code imports a removed export (`defaultPlaygroundSourceCutArgumentsV1`); needs reinstall |

## Still not done
- `repo verify cargo-members` (above), FE promote and real-event tests of `🌳️roots`, the full CJ TS suite.
