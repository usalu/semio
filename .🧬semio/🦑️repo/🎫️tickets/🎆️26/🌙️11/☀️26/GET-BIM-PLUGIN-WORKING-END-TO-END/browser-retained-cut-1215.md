# Browser Retained Cut

The regular playground launch captured `bd19f1d86e003b7e3bb03c215f8b9db9bc3a97b845a2e2edb498ba8fc0614451`; descriptor compilation failed because `semio-framework-value-native-schema` refers to nonexistent `drive::Settlement`. A subsequent live correction was overwritten before the next capture, `7b364928d49d54edd3932afb9c043e0bf4f8275ec24f10ac27b3b3a894ac657d`, which contains the same field. That run was cancelled before building its known-broken cut.

The owned playground route accepts `--source-cut=<digest>` and loads `withRetainedPlaygroundPreparationOverlayV1`. It verifies a retained playground cut and catalog before preparing the component closure and serving an owned overlay. A plain `--source-cut` creates a new cut from live state, and therefore does not remove the race before capture. The retained route requires an actual repository-managed cut, not an edited snapshot presented as one. A corrected retained cut has not yet been established.

The retained playground preparation wrapper sets `live=true`, so it compares the live root entries when re-acquiring the cut. The separate `withRetainedSourceCutPreparationOverlayV1` skips this comparison, but is not the playground route. Consequently an existing corrected playground cut does not by itself solve a live reversion; the corrected live source must remain consistent for the supported route.

A managed `--source-cut` launch captured `c4f1199c0478`; inspection found all three stale patterns in the matcher, including `drive::Settlement`. The launch began compiling before it emitted a capture identifier; it was cancelled immediately after the source path appeared in compiler output and the capture was inspected. The live replica correction must hold during capture and verification before another expensive attempt.

A bounded local pause enabled capture `2c410b0e7e21038b6fbf15ecc22de5ba8241f22a1d89946bc77d984f3e44f4ed`; both corrected matcher hashes matched the intended bytes and stale patterns were absent. Sync was restored. The retained playground build is running against this cut.

Acceptance preflight without browser launch: repo-selected Chromium 1248 executable exists. Managed Python with `PYTHONPATH=.cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages` loads IfcOpenShell 0.8.4.post1, lxml 6.1.3, pypdf 6.19.0 and shapely 2.1.2. The runner needs cut-scoped publication options for this launch.

The first retained build finished the surface and graph renderers and published descriptor emitter `74d39561…`; it was waiting on component lane host-free admission when cancelled (exit 130) to release its lease for the replacement. The replacement explicitly selects the same-cut emitter pin and retained cut. The initial pinned request failed with the root usage error because request schema excluded BIM; after the changes below it passed request admission and entered retained preparation.

Changed files:
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`: admit BIM explicit emitter only for a retained digest.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts`: remove the parent-verified emitter flag from BIM overlay child arguments.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/🎮️cut-route.json`: retained BIM pin acceptance vector.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🧬️schema/🔣️.json`: include BIM in prepared descriptor selections.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts`: require the emitter selection in BIM held preparation when verifying a retained pin.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts`: verify the pinned descriptor against the exact held BIM cut, including origin and source/compiler digests, before use.
- Ticket `capture-bim-cut.ts` and `bim-pinned-emitter.test.ts`: bounded capture and request/selection test inputs.

Validation: initial real pinned launch rejected with usage (red). `repo test-file` timed out at its MCP boundary without a result; no matching test process remained. `repo tools exec --light bun -- test` ran the cut-route and ticket pin test (5 pass, 118 assertions), including a SQLite independent oracle for digest admission. Ajv independently accepted retained BIM pin and rejected the same request without a source digest. The exact pin hashes and both captured matcher hashes were verified.

Pinned rerun accepted and verified the emitter, then encountered the same component lane host-free gate. Its live headroom lease was `component/cd70a30f711a`, 4,831,680,921 bytes, PID 29290. Rust home free was 5,559,660 KiB at observation; later host free fell to 16.80 GB and Rust home free to 4.11 GB. The last logged birth wait was 241 s, lane `pf281ad`, reason `host-free`. Per coordination the pinned launcher was cancelled to release its leases for the native model; the exact retained cut and immutable emitter pin remain available for retry after storage is reclaimed.

The existing held-pin verifier suite also passed (9 tests), including rejection of a foreign cut, changed source, changed Cargo inputs, wrong pin, forged proof and changed artifact. This validates the exact-cut verifier reused for BIM.

Overlay image investigation: `lsof -n /Users/ueli/.lv` showed local resident change-journal host PID 3334 holding many directories beneath `.lv/o/3f08/s/repo`, `repo-2` and `repo-3`, besides the active native stage and compiler working directories. Offline detach is unsafe while these holders run. The overlay volume owner serializes creation/attach with `~/.lv.lock` and uses non-force detach during setup; no repository overlay compaction or rotation command was found. The generic mounted-image kick policy states APFS block return is reliable only for containers at most 32 GiB; the overlay policy declares 128 GiB, and `hdiutil compact` refuses an attached image. No detach, compaction, or holder changes were made.
