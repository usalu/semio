# Work of 15 to 21 December that older texts had replaced

Rows of `~/.local/share/semio/unsealed-2026-12-29/lost-15-21.tsv`; `#` counts its rows without the `tickets` area, from 0 in file order. `measured` means run on an APFS clone, never on live.

## `🦑️repo` (32 files), stage `lost-december-repo-stage`

| # | path (end) | put back | who lost / who put | verdict | why | fault it explains |
|---|---|---|---|---|---|---|
| 100 | `🚪️dispatch/🧪️tests/🦀️.rs` | 17 12:24 | g1-m08 / g1-server | earlier wins | Added assertions and the private install driver; names exist (read). | - |
| 101 | `📥️opening/♻️reset/📋️project.json` | 17 01:34 | g1-m03 / g1-m14 | fine | The `retire-product-lane` command the target ran was removed from `📜️script.ts` later (g1-server, 20 December; read in the journal). | - |
| 102 | `🏪️store/🔒️custody/compiler_telemetry.rs` | 17 18:48 | g1-m16 / g1-server | earlier wins | Live refuses the mounted-image backend and any require or prefer setting; the selection crate is already a dependency (read). | compiler memory peaks are not read on a mounted store |
| 103 | `♻️auto-reclaim/🧪️tests/🟦️.ts` | 17 15:22 | g1-m17 / g1-server | earlier wins | Two tests added; 10/10 with them (measured). | - |
| 104 | `🩺️doctor/🔌️ports/🦀️.rs` | 17 15:22 | g1-m15 / g1-server | earlier wins | `disk-arbitration` probe imports `observe_command`, which live lacks; the probe is not mounted by any crate (read). | none: the probe is not compiled |
| 105 | `🧪️tests/🧼️workspace-cleanup-stray-processes/🟦️.ts` | 16 23:20 | g1-m01 / g1-m07 | join | Live test reads a TypeScript command that is gone; the Rust cleaner test it asks for was also replaced and is brought back from the journal (read; the TypeScript half passed on the clone, the Rust test not run). | the cleanup law test is red |
| 106 | `🧪️tests/📏️volume/growth-command.test.ts` | 18 16:33 | g1-m18 / g1-server | unsure | Needs `observeRepositoryImageHoldersV1` in `♻️reset/🧰️maintenance/🟦️.ts`; no journal version has it. | - |
| 107 | `🛂️names/🧪️tests/🟦️.ts` | 16 07:47 | g1-server / g1-m07 | earlier wins | Goes with row 116; 6/6 (measured). | - |
| 108 | `📍️placement/🧪️tests/🟦️.ts` | 16 23:33 | g1-m17 / g1-m15 | unsure | Tests `laneHomeFallbackV1`; goes with rows 109 and 122. | - |
| 109 | `🧪️tests/⏳️birth-wait/🟦️.ts` | 16 23:33 | g1-m17 / g1-m15 | unsure | Needs `🏊️pool/🟦️.ts` to call the fallback; no journal version does. | - |
| 110 | `🏭️farm/👷️deriver/🟨️.mjs` | 16 07:47 | g1-m03 / g1-m07 | unsure | Sends `phases` that no version of the farm parent reads. | no owner phase times are reported |
| 111 | `🤖️journey-driver/🧭️journeys/🦀️.rs` | 15 16:40 | g1-m08 / g1-m03 | earlier wins | The journeys crate has no `crate::steps`; they live in the driver crate it depends on (read). | the dashboard journey tests cannot compile |
| 112 | `🧪️tests/🛫️single-flight/fingerprint-admission.json` | 17 12:31 | g1-m03 / g1-m10 | earlier wins | The test reads `admission` and `requests`; 8/8 with the file (measured). | scheduler admission test red (measured) |
| 113 | `🧫️fixtures/🚀️runtime-bootstrap/🔣️.json` | 17 15:22 | g1-m14 / g1-server | join | Only the Node version: `Dockerfile` and `package.json` say 24.22.3; the inspector command and ports of the replaced text no longer match live (read). | the container bootstrap check refuses the Dockerfile |
| 114 | `🧪️tests/🐍️oracle/🐍️.py` | 16 23:34 | g1-m17 / g1-m07 | fine | Nothing on live sends the `prior` request (read). | - |
| 115 | `🍎️substrate/🌱️birth/🎛️owner.ts` | 18 22:13 | g1-m05 / g1-server | fine | A temporary trace writing to `/tmp` (read). | - |
| 116 | `🧭️selection/🛂️names/🟦️.ts` | 16 07:47 | g1-server / g1-m07 | earlier wins | Adds an injectable inference port; goes with row 107. | - |
| 117 | `🛰️sidecar/🪜️priority/🟦️.ts` | 17 16:37 | g1-m14 / g1-server | fine | The older import is valid on live (read). | - |
| 118 | `📸️cut/🧪️tests/retained-overlay.test.ts` | 17 15:27 | g1-m20 / g1-server | join | The added test only; live line 10 matches the live source. 3/3 (measured). | - |
| 119 | `🛰️remote-operation/🧪️tests/fleet-ranking.test.ts` | 20 12:23 | g1-m04 / g1-m14 | fine | The stricter text fails 1 of 11 on live, which passes now (measured). | - |
| 120 | `📖️texts/🧪️tests/🟦️.ts` | 16 07:47 | g1-server / g1-m07 | earlier wins | 3/3 with it (measured). | commit texts test red (measured) |
| 121 | `🧪️test/🕸️dependencies/🟨️.mjs` | 16 07:47 | g1-m08 / g1-m07 | earlier wins | Parses TOML through the runtime interface instead of requiring the library; plain Node fails to load the module with either text (measured), bun loads it (measured). | - |
| 122 | `🏊️pool/📍️placement/🟦️.ts` | 16 23:33 | g1-m17 / g1-m15 | unsure | The fallback itself; unused without the pool. | - |
| 123 | `🏗️composition/🌐️host/🟨️.d.mts` | 16 23:34 | g1-m17 / g1-m12 | earlier wins | Declares two exports that `🟨️.mjs` has and a test imports (read). | typecheck of the host-seal test |
| 124 | `🧭️repo-cli/🏃️script-runtime/selected_source.rs` | 17 05:14 | g1-m07 / g1-server | fine | Live matches the `declared_registry` signature (read). | - |
| 125 | `🛰️broker/🔖️attempt/📡️wire.rs` | 20 11:56 | g1-m07 / g1-server | fine | Live has both constants already (read). | - |
| 126 | `🔐️consent/🔏️identity/🟨️.d.mts` | 20 16:11 | g1-m21 / g1-m18 | fine | Live has both declarations already (read). | - |
| 127 | `📦️artifacts/🧪️tests/optional-group.test.ts` | 16 07:47 | g1-m12 / g1-m07 | earlier wins | The source says `root,consume,true` (read). | optional-group test red |
| 128 | `📥️opening/🔄️refresh/🟦️.ts` | 16 23:33 | g1-m17 / g1-m07 | earlier wins | Passes the accepted exit statuses to the owned command; without it `lsof` status 1, meaning no holder, is an error (read). | image reclaim on refresh reads a free image as a failure |
| 129 | `📸️cut/📨️layout-ready/🟦️.ts` | 16 23:34 | g1-m17 / g1-m15 | fine | Both import forms resolve (read). | - |
| 130 | `📦️dependencies/🪴️image-growth/🟦️.ts` | 20 06:39 | g1-m21 / g1-server | fine | Live imports the report from its own module (read). | - |
| 131 | `🛤️session/🤝️release/🦀️.rs` | 20 15:29 | g1-m04 / g1-m03 | fine | Live matches the `attach_observed` signature (read). | - |

Counts: earlier wins 13, join 3, fine 11, unsure 5.

## Where "measured" was red with live and green with the stage in one clone

Repo: rows 112, 120, 107 (107's red may be the clone lacking `📋️build-owners.json`). Os: rows 68/69. Modules: 46/53, 49. Pending restores, `echo-revert` and census warnings were rerun in one clone: 3, 2 and 3 failures with live's text, none with the stage. Green with both texts (added tests only): 77, 103, 118, 43, the PDF rows. Every source folder of the clones was an APFS clone; only `node_modules` directories were links into live, and the tests import the staged files by relative path (read).

## `💻️os` (32 files), stage `lost-december-os-stage` (11)

Counts: earlier wins 9, join 2, unsure 7, fine 14.

| # | path (end) | put back | who lost / who put | verdict | why |
|---|---|---|---|---|---|
| 68 | `🧫️fixtures/📈️hydration-progress/🔣️.schema.json` | 17 15:22 | g1-m15 / g1-server | earlier wins | The live test reads `law.ran`; red with live, green with the stage (measured). |
| 69 | `🧫️fixtures/📈️hydration-progress/🔣️.json` | 17 15:22 | g1-m15 / g1-server | earlier wins | Goes with row 68. |
| 70 | `🧪️tests/🧫️fixtures/🔣️.json` | 17 08:26 | g1-m14 / g1-server | earlier wins | The router reads `mountedWindowAppIds` (read). |
| 71 | `🧪️tests/💼️inference-service-law/🦀️.rs` | 17 08:58 | g1-m14 / g1-m20 | join | Two tests and their import; names exist (read). |
| 72 | `🧪️tests/📜️contract/🦀️.rs` | 17 10:58 | g1-m14 / g1-m07 | join | First test only; the second needs a field `pending_close_owner` that live does not have (read). |
| 73 | `🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs` | 17 07:41 | g1-m14 / g1-server | unsure | Needs `declared_history_owner` (see below). |
| 74 | `📃️mounted/🧪️tests/🦀️.rs` | 17 08:46 | g1-m14 / g1-m07 | unsure | Needs `witness_abandon_identity_matches`, in no current file. |
| 75 | `🧪️tests/🧫️fixtures/editor-ownership.json` | 17 04:35 | g1-m14 / g1-m15 | earlier wins | Live unions IO and owned formats; adds the case for it. Live was not red: the old pair passes too (measured). |
| 76 | `🔀️extension-router/🧬️schema/headless-evaluation.json` | 17 09:15 | g1-m14 / g1-m03 | earlier wins | Data the router reads; without it an attached window gets no preview kick (read). |
| 77 | `🎟️issuer/🧪️tests/🟦️.ts` | 17 10:00 | g1-m14 / g1-m17 | earlier wins | 7/7 with it (measured). |
| 78 | `🖥️host/⚠️failure/🦀️.rs` | 16 23:28 | g1-m13 / g1-server | fine | A debugging print. |
| 79 | `🔬️quick/📖️artifact-resources-and-probe-edits/🦀️.rs` | 17 09:34 | g1-m14 / g1-m07 | earlier wins | Adds history assertions to one test (read). |
| 80 | `🧪️tests/🪙️fold-law/🦀️.rs` | 17 15:22 | g1-m15 / g1-server | unsure | Needs `hydration_step_ran`, in no journal. |
| 81 | `🩺️typed-operation-faults-and-raw-input/🧯️bounded/🦀️.rs` | 17 01:05 | g1-m14 / g1-server | fine | No caller outside the crate (read). |
| 82 | `🎞️media/📥️original-media/📥️document-collector.rs` | 17 00:29 | g1-m14 / g1-server | earlier wins | Two bound assertions the receiver satisfies (read). |
| 83 | `🔬️unit/🔄️refused-reload-and-erased-close-demand-laws/🦀️.rs` | 17 15:22 | g1-m17 / g1-server | fine | Both forms fit `FnOnce` (read). |
| 84 | `🧪️tests/🔬️app-declarations-fixture/🦀️.rs` | 16 23:32 | g1-m17 / g1-m15 | fine | The older import is re-exported (read). |
| 85 | `🧪️tests/🧬️mutation-fixtures-dummy/🦀️.rs` | 16 23:32 | g1-m17 / g1-m12 | fine | Older import valid through `tool_contract` (read). |
| 86 | `🧪️tests/🧬️mutation-fixtures-transaction/🦀️.rs` | 16 23:32 | g1-m17 / g1-m12 | fine | As row 85. |
| 87 | `📥️staging/🚪️ingress/🦀️.rs` | 16 23:32 | g1-m17 / g1-m12 | fine | As row 85. |
| 88 | `📦️packages/🦀️rust/Cargo.toml` | 16 23:32 | g1-m17 / g1-server | fine | Dependencies only the newer imports need. |
| 89 | `🎞️media/📥️original-media/blob-ingest-test.rs` | 17 01:11 | g1-m14 / g1-server | unsure | Larger test grant; needs the Rust test run. |
| 90 | `📦️packages/🦀️rust/📋️project.json` | 15 16:40 | g1-m08 / g1-m03 | fine | Project name only. |
| 91 | `🪶️native-retirement/🧪️tests/🦀️.rs` | 16 04:00 | g1-m12 / g1-m20 | unsure | Retirement test; needs the Rust test run. |
| 92 | `🧪️tests/🧫️fixtures/🔣️.json` | 16 04:00 | g1-m12 / g1-m20 | unsure | Fixture of row 91. |
| 93 | `💧️hydration/🧪️tests/hydration-progress.test.ts` | 16 07:55 | g1-m20 / g1-m07 | unsure | Adds a `batch` law no fixture has. |
| 94 | `👷️job/📸️projection/🦀️.rs` | 17 12:22 | g1-m20 / g1-m08 | fine | The move into the ownership crate is not on live; live is consistent (read). |
| 95 | `🧪️tests/🤝️admission/🦀️.rs` | 16 23:39 | g1-m14 / g1-m07 | fine | An added debugging print. |
| 96 | `💼️jobs/🚪️io/🦀️.rs` | 16 12:05 | g1-m20 / g1-m14 | fine | Older import valid (read). |
| 97 | `📦️packages/🦀️rust/Cargo.toml` | 16 23:32 | g1-m17 / g1-m15 | fine | As row 88. |
| 98 | `🧪️tests/🧫️fixtures/editor-ownership.test.ts` | 17 04:35 | g1-m14 / g1-m15 | earlier wins | Goes with row 75. |
| 99 | `📦️packages/🦀️rust/Cargo.toml` | 17 20:33 | g1-server / g1-m14 | fine | As row 94; `root.rs` is an orphan on live. |

### `declared_history_owner`: unsure

g1-m14 added it to `🌉️mcp/…/🔌️plugin-activation-and-bindings/🦀️.rs` on 17 December (last text `fab4d348`, 10:12); g1-m15, g1-m03 and g1-m17 put the older text `48fb6921` back within a minute. That file is not on the list. g1-m14 built on the older text on the 22nd and 23rd, so dropping it may be intended. Rows 73 and 79's neighbours rest on it. It would settle: g1-m14's author saying whether an artifact schema with two owners still has to be told apart by its history, or a run of the gateway test with two declared owners of one schema. No stage.

## Framework modules (25 files), stage `lost-december-modules-stage` (7)

Counts: earlier wins 7, unsure 2, fine 16.

| # | path (end) | put back | who lost / who put | verdict | why |
|---|---|---|---|---|---|
| 43 | `🧪️tests/⌨️pure-command/🟦️.ts` | 17 08:03 | g1-m14 / g1-m07 | earlier wins | Witness tests; 4/4 with them (measured). |
| 44 | `🧪️tests/⏳️waits/🟦️.ts` | 17 12:23 | g1-m14 / g1-m07 | unsure | The added test fails: the broker never logs the line it expects (measured). |
| 45 | `🏗️native-build/📣️diagnostics/🟦️.ts` | 21 16:29 | g1-m07 / g1-server | fine | Live has the progress function. |
| 46 | `🩹️stale/🧪️tests/🟦️.ts` | 16 15:21 | g1-m20 / g1-m07 | earlier wins | With row 53: the new test fails on live's code, passes with both (measured). |
| 47 | `🧾️claim/🧬️schema/🔣️.json` | 20 23:46 | g1-m04 / g1-m12 | fine | Live schema has `RecoveredWitness`. |
| 48 | `🐕️watchdog/🧬️schema/🔣️.json` | 21 13:22 | g1-m07 / g1-m22 | fine | Live has the sender notices under other keys (measured: the notice prints). |
| 49 | `🏃️process/💾️state/🟦️.ts` | 17 10:41 | g1-m20 / g1-m03 | earlier wins | `namespace.test.ts` red on live, green with it (measured). |
| 50 | `🏃️process/🐕️watchdog/🟦️.ts` | 21 13:21 | g1-m07 / g1-m22 | fine | As row 48. |
| 51 | `🐕️watchdog/🔬️wait-state/🟦️.ts` | 15 21:14 | g1-m20 / g1-m14 | fine | Order of two functions. |
| 52 | `📁️directory-partition/📤️publication/🟦️.ts` | 17 02:05 | g1-m14 / g1-server | earlier wins | Wires the existing fold-collision guard into publication (read). |
| 53 | `💾️storage/🩹️stale/🟦️.ts` | 16 15:21 | g1-m20 / g1-m07 | earlier wins | With row 46. |
| 54 | `🧪️tests/🧊️stale-unowned-swap/🔣️.json` | 16 15:57 | g1-server / g1-m14 | fine | The newer fixture fails live's law (measured). |
| 55 | `🧪️tests/🌫️background-yield/🟦️.ts` | 15 09:29 | g1-m14 / g1-server | fine | The newer policy key fails (measured). |
| 56 | `🏗️artifact/🧪️tests/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | History records carry `peakChargedBytes` and `pressured`, as the live type does (read; not runnable on the clone). |
| 57 | `🌡️host-capacity/🧮️scheduler-room/🟦️.ts` | 17 15:12 | g1-m07 / g1-server | unsure | The test fails with either text (measured). |
| 58 | `📦️artifacts/🏗️native-build/🟦️.ts` | 20 17:30 | g1-m03 / g1-m02 | fine | Only extra re-exports, nobody imports them through the package. |
| 59 | `🪡️field/🧳️preparation/🦀️.rs` | 20 17:07 | g1-m16 / g1-m17 | fine | Live has `is_pristine`. |
| 60 | `🧬️vp8l/🎞️job/🧪️tests.rs` | 16 23:28 | g1-m17 / g1-server | fine | Belongs to a split VP8L layout; live's paths are valid through re-exports (read). |
| 61 | `🎞️job/🧬decoder/🦀️.rs` | 16 23:28 | g1-m17 / g1-server | fine | As row 60. |
| 62 | `🔲️pixels/♻️retirement/🦀️.rs` | 16 23:28 | g1-m17 / g1-m12 | fine | Both re-export paths exist. |
| 63 | `🗃️output/🔐️owned/🦀️.rs` | 16 23:28 | g1-m17 / g1-server | fine | As row 60. |
| 64 | `🎨entropy/🗃️output/🧪️tests.rs` | 16 23:28 | g1-m17 / g1-server | fine | As row 60. |
| 65 | `🎨transforms/🌿️subtract-green/🦀️.rs` | 16 23:28 | g1-m17 / g1-server | fine | Visibility only, needed by the split layout. |
| 66 | `🎼️huffman/🧾️description/🧪️tests.rs` | 16 23:28 | g1-m17 / g1-server | fine | Live's module path is the right one (read). |
| 67 | `🏗️compiler/🧪️tests/🦀️.rs` | 20 09:31 | g1-m04 / g1-m08 | earlier wins | Adds the `shows_inputs` assertions; the field exists (read; Rust not run). |

## Plugins (13 files), stage `lost-december-plugins-stage` (8)

Counts: fine 4, earlier wins 8, unsure 1.

| # | path (end) | put back | who lost / who put | verdict | why |
|---|---|---|---|---|---|
| 0 | `🧬️mutations/⚙️change-solver/🦀️.rs` | 16 01:33 | g1-m14 / g1-server | fine | The newer text formats an enum without `Display` (read). |
| 1 | `📦️packages/🦀️rust/Cargo.toml` | 16 04:40 | g1-m14 / g1-m20 | fine | The newer text moves a dependency the library uses to dev-dependencies (read). |
| 2 | `📸️snapshot/🛡️guard/🟦️.ts` | 16 07:46 | g1-m03 / g1-m07 | fine | An export nobody imports. |
| 3 | `🔬️unit/🪵️stock-edit/🟦️.ts` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | Two type casts. |
| 4 | `✏️editor/🧵️retained-page-drawing/🦀️.rs` | 16 23:37 | g1-m17 / g1-server | fine | Both module mounts exist. |
| 5 | `📋️clipboard/⚙️job/🧪️scan.rs` | 16 23:37 | g1-m17 / g1-m12 | unsure | Which crate includes the file was not established. |
| 6 | `🧪️tests/🔣️transport/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | PDF octet pattern; goes with rows 7, 8, 11, 12; 4/4 and 2/2 with the group, live 2/2 and 1/1 (measured, both green). |
| 7 | `🧪️tests/🛫️output/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | As row 6. |
| 8 | `🪪️native-json/🧬️schema/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | As row 6. |
| 9 | `🪟️details/🗂️dsl-provider/🦀️.rs` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | Skips read-only and oversized keys; names exist (read). |
| 10 | `🧪️tests/📄️document/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | Two more assertions; 8/8 (measured). |
| 11 | `🌱️value/🧬️octets/🛫️cos-output.json` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | As row 6. |
| 12 | `🧬️schema/🖼️resource/🟦️.ts` | 16 07:46 | g1-m12 / g1-m07 | earlier wins | As row 6. |

## Hub (6 files), stage `lost-december-hub-stage` (1)

Counts: make anew 1, earlier wins 1, unsure 4.

| # | path (end) | put back | who lost / who put | verdict | why |
|---|---|---|---|---|---|
| 13 | `🀄️wfc/🧩️component/🛂️.descriptor.semio` | 16 23:20 | g1-m14 / g1-m01 | make anew | Generated descriptor, not joined by hand. |
| 14 | `🤝️two-client-document/🖼️layout-signed-original/🏃️scenario.ts` | 16 23:25 | g1-m17 / g1-m12 | earlier wins | The native continuation of the scenario; its helpers exist, no caller passes `onNative` yet (read; not run). |
| 15 | `🌐️browser/🖍️pointer/gesture.mjs` | 16 23:25 | g1-m17 / g1-m12 | unsure | With rows 16 to 18: `journey.mjs` (not on the list) lost g1-m17's use of it on 16 December and g1-m17 rewrote the older text on the 24th. |
| 16 | `🌐️browser/🖍️pointer/🟦️.ts` | 16 23:25 | g1-m17 / g1-m12 | unsure | As row 15. |
| 17 | `🌐️browser/🖍️pointer/journey.d.mts` | 16 23:25 | g1-m17 / g1-m12 | unsure | As row 15. |
| 18 | `🖍️pointer/🧪️tests/🟦️.test.ts` | 16 23:25 | g1-m17 / g1-m12 | unsure | As row 15; this test expects the lost `journey.mjs`. |

## Staffage (24 files), stage `lost-december-staffage-stage` (24)

Counts: earlier wins 24.

| # | path (end) | put back | who lost / who put | verdict | why |
|---|---|---|---|---|---|
| 19 | `🐕️animals/red-fox/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 20 | `🎭️styles/futuristic/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 21 | `🐕️animals/pigeon/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 22 | `🎭️styles/futuristic/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 23 | `🎭️styles/futuristic/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 24 | `🎭️styles/futuristic/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 25 | `🪑️objects/used-viola/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 26 | `🧱️components/used-towel-radiator/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 27 | `🎭️styles/retro/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 28 | `🔌️appliances/shower-head/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 29 | `🎭️styles/retro/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 30 | `🎭️styles/retro/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 31 | `🎭️styles/aquarell/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 32 | `🪑️objects/used-harmonium/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 33 | `🪑️objects/used-moving-boxes/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 34 | `🪑️objects/used-spring-rocker/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 35 | `🎭️styles/aquarell/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 36 | `🧱️components/used-dry-rotor-inline-pump/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 37 | `🧱️components/used-insulated-copper-coils/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 38 | `🪑️objects/used-djembe-and-cajon/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 39 | `🐕️animals/red-squirrel/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 40 | `🎭️styles/goofy/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 41 | `🎭️styles/goofy/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |
| 42 | `🎭️styles/goofy/🔣️.json` | 16 07:46 | g1-m03 / g1-m07 | earlier wins | g1-m03's authoring; live equals the older text in all 24 files (measured). |

Staffage: the 12 asset files validate against the live schema with no error; the 12 rendition files give the same single `oneOf` error with either text (measured). No staffage test was run.

## `heads-vs-live.tsv`: 39 rows, an older entry on the hub (nothing changed)

`hub` means the text live has today, `newest` the newest journal entry. Judged from the first appearance of each text in the journals and the line sets (read and measured); ticket notes were not read through. newest 14, hub 24, unsure 1.

| # | path (end) | newest entry | right text | why |
|---|---|---|---|---|
| 0 | `REPO-RUST-CONTROL-PLANE-END-TO-END/semio-receipt-query-command-audit.md` | 16 15:11 g1-m03 | newest | Written later and contains all of the hub text. |
| 1 | `WFC-PRODUCTION-READY-END-TO-END/fix-engine.md` | 16 23:20 g1-m01 | hub | The hub text reports the finished runs; the newest entry is the earlier state. |
| 2 | `GIS-PLUGIN-END-TO-END/gis-hydration-stall-root-cause.md` | 16 23:20 g1-m01 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 3 | `GET-BIM-PLUGIN-WORKING-END-TO-END/bim-progress-0035.md` | 16 23:20 g1-m01 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 4 | `SEMIO-MCP-WORKING-END-TO-END/🧪️flow-ui-shell.jsonl` | 16 23:20 g1-m01 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 5 | `CLEAR-WORKFLEET-BLOCKERS/result-cln-served-stall.md` | 16 23:20 g1-m01 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 6 | `FINISH-STAFFAGE-END-TO-END/🎫️ticket.json` | 16 23:20 g1-m01 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 7 | `🪞️preview/🟦️.test.ts` | 16 23:20 g1-m01 | hub | The newest entry writes back an older assertion. |
| 8 | `🌱️minimal/🦀️.rs` | 16 23:23 g1-m17 | newest | Adds a paid admission to the minimal Drawing; nobody calls it on either side. |
| 9 | `CLEAR-WORKFLEET-BLOCKERS/result-fwc.md` | 16 23:23 g1-m08 | newest | Written later and contains all of the hub text. |
| 10 | `REPO-RUST-CONTROL-PLANE-END-TO-END/darwin-memory-admission-audit.md` | 17 02:20 g1-m03 | newest | Written later and contains all of the hub text. |
| 11 | `SEMIO-MCP-WORKING-END-TO-END/transaction-owner-harness.rs` | 17 03:28 g1-m07 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 12 | `LAYOUT-PLUGIN-END-TO-END/PROGRESS-AND-DEVELOPMENT-SPEED-20261217.md` | 17 13:03 g1-m15 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 13 | `SEMIO-MCP-WORKING-END-TO-END/machine-signing-owner-boundary.md` | 17 15:27 g1-m07 | unsure | Two lines differ (15 or 16 assertions), written within the same minute. |
| 14 | `BUILD-SEMIO-TECH-PLAY-ON-WORKER/exec-release-command.ts` | 17 16:34 g1-m11 | newest | Written later and much fuller. |
| 15 | `BUILD-SEMIO-TECH-PLAY-ON-WORKER/graph-retry-2026-12-13.md` | 17 16:34 g1-m11 | newest | Written later and contains all of the hub text. |
| 16 | `BUILD-SEMIO-TECH-PLAY-ON-WORKER/release-native-admission-retry.md` | 17 16:34 g1-m11 | newest | Written later and contains all of the hub text. |
| 17 | `LAYOUT-PLUGIN-END-TO-END/CODEX-LAYOUT-END-TO-END-20261216.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 18 | `GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-views-history.ts` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 19 | `DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verify-wfc-activation.py` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 20 | `DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/verify-wfc-activation.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 21 | `SEMIO-MCP-WORKING-END-TO-END/check-wgpu-window-native.py` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 22 | `SEMIO-MCP-WORKING-END-TO-END/describe-component.py` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 23 | `SEMIO-MCP-WORKING-END-TO-END/wasm-startup-investigation.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 24 | `SEMIO-MCP-WORKING-END-TO-END/wgpu-command-preview-boundary.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 25 | `SEMIO-MCP-WORKING-END-TO-END/wgpu-window-native-regression.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 26 | `PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES/HEALTH-SIDECAR-MEMORY-20261216.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 27 | `REPO-RUST-CONTROL-PLANE-END-TO-END/dashboard-queued-cancellation-probe.py` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 28 | `REPO-RUST-CONTROL-PLANE-END-TO-END/dashboard-task-status-filter.md` | 17 18:03 g1-m16 | hub | The newest entry writes back a text first seen before the hub's; the hub text is the later and fuller one. |
| 29 | `CLEAR-WORKFLEET-BLOCKERS/result-grf2.md` | 17 18:03 g1-m16 | hub | Contains everything in the newest entry and more. |
| 30 | `CLEAR-WORKFLEET-BLOCKERS/result-wrv.md` | 17 18:03 g1-m16 | hub | Contains everything in the newest entry and more. |
| 31 | `GET-PROCESS-WORKING-END-TO-END/actions-preload.js` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 32 | `GET-PROCESS-WORKING-END-TO-END/browser-serial-batch.py` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 33 | `GET-PROCESS-WORKING-END-TO-END/gen-actions-machines.py` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 34 | `GET-PROCESS-WORKING-END-TO-END/process-actions-machines-all.json` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 35 | `GET-PROCESS-WORKING-END-TO-END/process-actions-machines-concrete.json` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 36 | `GET-PROCESS-WORKING-END-TO-END/regen-descriptors.sh` | 17 18:39 g1-m16 | newest | Same batch of g1-m16 (18:39); the fuller lists. |
| 37 | `🧪️tests/🦀️.rs` | 17 18:39 g1-m16 | newest | The live process3d model has the recipes and `orientation` the newest test uses; the hub copy would not compile. |
| 38 | `red-squirrel/🔣️.json` | 17 18:47 g1-m16 | hub | The newest entry carries the oldest state (1:500 unavailable); the hub has it authored, and `lost-december-staffage-stage` holds a newer authoring still. |

## Where the 27 files left over stand (30 December, 04:00)

| Files | State |
|---|---|
| `lost-december-ts-stage`, 5 files: hydration fixtures (2), cancellation issuer's TypeScript test, stock-edit, two-client scenario | handed to the main session at 03:51; it is landing them |
| 6 PDF files, registry details guard | wait for the user's answer about g1-m12 (sync switched off there) |
| 6 below `🌉️mcp` | wait for the user's answer, with `lost-work-mcp-held` |
| 6 of `modules`, and `🧭️selection/🛂️names` (rows 107, 116) | taken by "Fleet: fast landings and tests", measured anew there; `🩹️stale` goes separately, because it lets a cleaner delete folders outside its root |
| `document-collector.rs`, cancellation contract, compiler test of `🔡️mutation-inputs` | wait for a Rust compile with `m15-back-code` |

Found by the same session: `🕳️blind-journal/🧪️tests/🟦️.test.ts` imports `contentRunsV1`, which its module lost on 20 December at 19:32, so that test can not run on live.
