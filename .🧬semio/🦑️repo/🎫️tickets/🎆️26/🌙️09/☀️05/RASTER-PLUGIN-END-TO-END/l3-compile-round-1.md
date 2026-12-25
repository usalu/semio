# l3 compile, round 1 (2026-12-24, 10:49–11:08)

One cargo at a time, offline, `SEMIO_OFFLOAD=never`, parallelism 1, 1,280 MB, all in `/private/tmp/l3`. Scripts: `l3-one-grant.sh`, `l3-two-grant.sh`, `l3-three-grant.sh` (several checks under one capacity grant). Logs: `🗑️generated/l3-*.txt`.

## Result
| Set | `check --lib` | tests |
| --- | --- | --- |
| `pen-path`, `pen-tool`, `view-rotation`, `surface-paint-zoom` | 4 of 4 | 6 passed |
| `semio-framework-pixels*` and `image-detach` | 35 of 36; `vp8l-entropy` fails (its fix is not compiled) | 69 passed, 1 failed, 2 ignored (16 crates) |
| 10 job-free raster crates | 10 of 10 | 10 passed (8 crates) |

`io-tile-import` and `selection` tests were left out: their dev dependencies reach `semio-framework-job`. No job or actor crate failed.

## Errors
| Kind | Where | State |
| --- | --- | --- |
| member of the wrong workspace | `view-rotation` manifest | fixed |
| `-p` matched no package (leaf crates are not in the root workspace's graph for `cargo -p`) | request | leaf crates checked from `🧰️framework` |
| E0432 missing trait `PrefixTable` | vp8l `🎼️huffman` (owned normal roster) | fixed: trait declared |
| E0624 private method (15) | vp8l entropy/backref against `Vp8lHuffman` | fixed: four methods `pub` |
| E0603 private trait `PrefixTable` | `vp8l-entropy` `📄️paid-literal.rs` re-export | fixed (`pub trait`), **not compiled** |
| E0433 `PixelEditError` not imported (2) | `materialize/⚙️job` | fixed, compiles |
| E0502 borrow of `self.runs` | `quick-mask/🪜️job` `push` | fixed, compiles |
| test failure | `pixels-bounded` `a_bounded_view_equals_the_whole_stack_job_at_every_split`: with layer `shade` active the frame differs from the whole-stack job | **open**, test unchanged. Suspect (not verified): seeded split of the compositor |
| test run stopped: `Cannot find package 'jsdom'` (generated-source producer `assets-build`) | raster tests | ran with temporary links to the live `node_modules` entries, removed afterwards |

The vp8l errors come from an unfinished crate split that live has too (live's `🎼️huffman/🦀️.rs` declares no `PrefixTable`); tell its owner.

## Before the compile
- Root, `🧰️framework` and `🌎️hub` locks refreshed offline; `cargo metadata` of framework, root, raster and hub runs cleanly.
- Raster lock: `lopdf` is in no local cache, so its dev dependency and the one test using it are out in l3 (`l3-lopdf-restore-on-landing.patch`); the lock was then seeded from the root lock and refreshed offline.
- l3's cargo home was empty: index and crates copied from the local registries.
- `check-raster-crates.sh` changes into the fleet checkout, so it was not used.

# Round 2 (11:09–11:15, stopped by the coordinator for the website build)
| Stage | State |
| --- | --- |
| `pixels-vp8l-entropy` | passes |
| five `surface-paint-*` | 4 pass; `view-turn` failed (E0308, a stray `;` in `ViewTurn::key`): fixed, **not compiled** |
| `job`, `job-worker-authority`, `job-worker`, `actor` | 4 pass |
| `raster-model`, `raster-mutations` | interrupted (rc 130) before anything was checked |
| `surface-paint` | stopped mid-build (rc 143) |
| raster crates | not started |

`bounded-view-seeded-adjustment.patch` applied to l3 after the stop, **not compiled, its test not rerun**.

## Prepared without compiling (after the stop)
- `l3-round-2.sh`: one capacity grant; refreshes the three locks offline, checks `view-turn` and `surface-paint`, then the 56 unchecked raster crates in manifest order, then the small tests (`BIG_TESTS=on` adds the six large test crates). TERM/INT/HUP kills its own children and exits; a step with exit > 128 ends the script. Tried with a stand-in for `repo`, not with cargo.
- Fixed by reading, not compiled: `surface-paint-stroke` lacked `semio-framework-pixels-symmetry`; `raster-io-media-bridge` lacked `semio-framework-pixels-tiles`.
