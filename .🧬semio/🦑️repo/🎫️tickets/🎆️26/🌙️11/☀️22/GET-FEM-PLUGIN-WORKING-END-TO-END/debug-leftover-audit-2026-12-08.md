# 🔍️ Debug Leftover Audit 2026-12-08

Read-only audit of Rust and TypeScript source for ad-hoc debug instrumentation that should not ship. No files were edited and no git command that modifies state was run.

Coverage notes:
- `C:\semio\🧰️framework\🔨️modules\🏪️store` does not exist. The store root was searched at `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store`, the only store path that exists.
- The job root (`C:\semio\🧰️framework\🔨️modules\🧵️job`) has no `[DIAG`, `[probe]`, `[DEBUG` or `dbg!(` markers. Its only prints are gated or test-only.
- The action-bus root has no print macros at all. `observe_heap_allocations_on_this_thread` appears only in test assertions, never to print.
- No `[DIAG`, `[DIAG-UNIT]`, `[probe]`, `[DEBUG` or `dbg!(` hits exist in any of the five roots, apart from a test that asserts the absence of `[DEBUG]`.
- No print-capping thread_local counters exist in the fem root.
- Git status is `git diff HEAD --name-only` against the file: "uncommitted" means the file differs from HEAD, "committed" means it matches HEAD.

## 🚫️ Leftover debug instrumentation (ungated, should not ship)

| # | File | Line | Marker / call | Gated? | Git vs HEAD | Verdict |
|---|---|---|---|---|---|---|
| 1 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🧵️instance\🧾️typed-operations\📥️staging\📬️publication\🏃️mounted-run-and-pump\🦀️.rs` | 290 | `[stallprobe] pre op=…` | No. Only a thread_local cap of 120 | uncommitted | Remove |
| 2 | same as #1 | 329 | `[stallprobe] op=…` | No. Only a thread_local cap of 80 | uncommitted | Remove |
| 3 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\📬️paged-one-item\🧬️mutation-apply\🦀️.rs` | 22 | `[PROBE4 once-none]` | No. Static AtomicUsize cap of 6 | uncommitted | Remove |
| 4 | same as #3 | 225 | `[PROBE4 idle]` | No. Static AtomicUsize cap of 8 | uncommitted | Remove |
| 5 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\⚙️engine\🧳️bundle\🦀️.rs` | 103 | `[stallprobe] store …` | No. thread_local cap of 400. Line 102 in the same file is gated by `batch_diagnostics_enabled()` and is fine | uncommitted | Remove line 103 |
| 6 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\⚛️reactor\🏃️runtime\📥️staging\♻️reactor-lifecycle\🧯️cleanup-pumps\🦀️.rs` | 184 | `[TRACE] maintenance stage=…` via `eprintln!` | Partly. Gated only by a 2 ms duration threshold, not `runtime_diagnostics_enabled()` | uncommitted | Gate with `runtime_diagnostics_enabled()` or route through the trace facility |
| 7 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\⚛️reactor\🏃️runtime\🧰️ops\🧾️typed-operations\🦀️.rs` | 81 | `[TRACE] typed-operation slots …` | No for new peak and drain, which print by design (doc comment: "leak signal"). Intermediate transitions are gated | uncommitted | Decide: keep only behind `runtime_diagnostics_enabled()`, or remove |
| 8 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🖥️host\🎭️guest-runtime\🏠️wasmtime-host-state-and-wit-hosts\🦀️.rs` | 150 | `[actor:{id}:trace] {name}` from guest `trace_span` | No | committed | Gate or route through trace facility |
| 9 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🖥️host\📥️imports\🦀️.rs` | 596 | `[actor-async:{id}:trace] {name}` from guest `trace_span` | No | committed | Gate or route through trace facility |
| 10 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🖨️describe\🛂️descriptor-emission\🦀️.rs` | 68 | `[describe:trace] {name}` from `trace_span` | No | committed | Gate or route through trace facility |
| 11 | same as #10 | 441, 444, 449, 528, 530, 598 | `[describe] owned phase=compile / execute / codec / prepare … elapsed_ms=…` | No. Timing and fuel progress lines | committed | Gate with `runtime_diagnostics_enabled()` or remove |
| 12 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\📦️packages\🦀️rust\📜️script.ts` | 417–418 | `console.log("[TRACE] retained-structural-refusal …")` | No. Build and test script progress output | committed | Low. Keep only if the script is a dev tool |

## ⚠️ FEM test helpers printing unconditionally

| # | File | Line | Marker / call | Gated? | Git vs HEAD | Verdict |
|---|---|---|---|---|---|---|
| 13 | `C:\semio\✏️s\🔌️plugins\🏗️fem\🗿️artifacts\◻️2d\🏅️standards\🔖️1\🪆️subsets\🌐️any\✏️editor\🧪️tests\🔁️results-settle\🦀️.rs` | 82, 433, 452, 477 | `eprintln!("overlap stage: …")` | No. Prints on every settle | committed | Remove |
| 14 | `C:\semio\✏️s\🔌️plugins\🏗️fem\🗿️artifacts\◻️2d\🏅️standards\🔖️1\🪆️subsets\🌐️any\✏️editor\🧪️tests\🖱️pointer-stall\🦀️.rs` | 94, 127 | `eprintln!("after … hovers/clicks …")` | No | committed | Remove |
| 15 | `C:\semio\✏️s\🔌️plugins\🏗️fem\🗿️artifacts\🧊️3d\🏅️standards\🔖️1\🪆️subsets\🌐️any\✏️editor\🧪️tests\🖱️pointer-stall\🦀️.rs` | 72 | `eprintln!("after … hovers …")` | No | committed | Remove |

## 🧪 Test-only prints (lower severity, ungated, not in shipped code)

| # | File | Line | Marker | Git vs HEAD |
|---|---|---|---|---|
| 16 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🔌️plugin\🧪️tests\🔬️app-app-builder\💬️dialogs-commands-and-registry\🦀️.rs` | 148 | `[STATS]` | committed |
| 17 | `…\🔌️plugin\🧪️tests\🔬️tool-run-part-1\🎯️base-change-chords-and-retarget\🦀️.rs` | 49, 128, 195 | `[STATS]` | committed |
| 18 | `…\🔌️plugin\🧪️tests\🔬️tool-run-part-1\📖️reader-windows-and-panel-fixtures\🦀️.rs` | 39, 101 | `[STATS]` | committed |
| 19 | `…\🔌️plugin\🧪️tests\🔬️tool-run-part-1\🔢️action-arg-carriers-and-read-only-runs\🦀️.rs` | 33, 62 | `[STATS]` | committed |
| 20 | `…\🔌️plugin\🧪️tests\🔬️tool-run-part-1\🔢️action-arg-carriers-and-read-only-runs\🧪️read-only\🦀️.rs` | 29 | `[STATS]` | committed |
| 21 | `…\🔌️plugin\🧪️tests\🔬️tool-run-part-1\🛑️terminal-run-and-retained-config-close\🦀️.rs` | 47, 120 | `[STATS]` | committed |
| 22 | `…\🔌️plugin\🧪️tests\🔬️plugin-runtime-plugin-builder-contract-part-3\🎟️typed-operation-slots\🦀️.rs` | 140 | `[CROSSINGS]` | committed |
| 23 | `…\🔌️plugin\🧪️tests\🧪️history-edit-acceptance\🦀️.rs` | 197, 208, 240, 260, 277 | `[history-edit-*]`, `[documents-reload]` | committed |
| 24 | `…\🔌️plugin\🧪️tests\🧪️history-edit-acceptance\🔢️end-to-end-assertion-census-and-search\🦀️.rs` | 68, 69 | `[reserved-commit-close]` | committed |
| 25 | `…\🔌️plugin\🛠️tool-machine\🫧️host\🧪️tests\🦀️.rs` | 34, 57 | `[SCRUB-HOST]`, `[TAG-REGISTRY]` | committed |
| 26 | `…\🔌️plugin\👷️job\📨️emission\🎟️capture\🧪️tests\🦀️.rs` | 183 | `[OWNED-EMISSION]` | committed |
| 27 | `…\🔌️plugin\🧪️tests\🧪️shardclient-reserved-response-settlement\🚀️worker-bootstrap\🟦️.ts` | 193, 217 | `console.log("[TRACE] …")` | committed |
| 28 | `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\🧪️tests\🌅️bin-05\🔬️unit\🗜️pack-value-fixture-and-typed-child-member-laws\🦀️.rs` | 87, 113 | `[pack_value_fixture]`, `[pack_wire_value_fixture]` | committed |

## ✅ Gated or legitimate (no action)

| File | Line | Marker | Why it is fine |
|---|---|---|---|
| `…\⚛️reactor\⏲️tasks\🔗️extension-continuation\🦀️.rs` | 54 | `[TRACE]` | Inside `runtime_diagnostics_enabled()` (line 53) |
| `…\⚛️reactor\🏃️runtime\📦️instances\🔁️cleanup-turns\🦀️.rs` | 78 | `[TRACE]` | Inside `runtime_diagnostics_enabled()` (line 77) |
| `…\🧵️instance\🏁️close-maintenance\🪜️maintenance-ladder\🦀️.rs` | 92 | `[TRACE]` | Inside `runtime_diagnostics_enabled()` (line 91) |
| `C:\semio\🧰️framework\🔨️modules\🧵️job\⏱️context\🧪️testkit\🦀️.rs` | 78 | `overdraw` eprintln | Inside `runtime_diagnostics_enabled()` (line 74), capped at 8. Committed |
| `C:\semio\🧰️framework\🔨️modules\🧵️job\👷️worker\🎟️authority\🦀️.rs` | 282 | `worker quarantine` eprintln | Inside `runtime_diagnostics_enabled()`. Committed |
| `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\🧵️operation-wire\📦️output\🦀️.rs` | 65 | operation output extent | Inside `runtime_diagnostics_enabled()`, capped at 8. Committed |
| `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\🎮️one-item\📬️publication\📥️lifted\🧵️canonical-edit\🦀️.rs` | 23 | env check | Returns unless `SEMIO_RUNTIME_DIAGNOSTICS` is set |
| `C:\semio\🧰️framework\🛍️products\💻️os\🔨️modules\🏪️store\⚙️engine\🧳️bundle\🦀️.rs` | 102 | batch publication blocked | Gated by `batch_diagnostics_enabled()` (env `SEMIO_RUNTIME_DIAGNOSTICS`) |
| `…\🔌️plugin\🌐host\🦀️.rs` | 526 | `[{level}] {message}` | Guest log sink, the intended log channel |
| `…\🔌️plugin\🖥️host\🎭️guest-runtime\…\🦀️.rs` and `…\📥️imports\🦀️.rs` | 139, 585 | `[actor:…]` / `[actor-async:…]` log | Guest `log` channel, not trace |
| `…\🔌️plugin\🖥️host\🧵️shard\👶️child\🦀️.rs` | 59–100 | `[semio-shard]` | CLI child process output |
| `…\🔌️plugin\🧬️schema\🩹️guest-fault\🦀️.rs` | 76 | `[semio-plugin panic]` | Panic hook |
| `…\🏪️store\👷️worker\🦀️.rs` | 20 | `[semio-worker panic]` | Panic hook |
| `…\✏️s\🔌️plugins\🏗️fem\…\🧩️json\🏗️generate\🦀️.rs`, `…\📖️reader\🦀️.rs`, `…\🏭️bridge\🦀️.rs` | various | `[generate]`, `report(…)`, usage | CLI protocol output |
| `…\✏️s\🔌️plugins\🏗️fem\…\🏭️generator\📜️script.ts` | various | `[generator]` | CLI tool output |
| `…\🏪️store\👷️worker\…\🟦️.ts` | various | `[backbone-worker]` | `console.error` on real failures |

## 🔎 Summary

- Ungated and should not ship: 5 `[stallprobe]` / `[PROBE4]` probes (rows 1–5), plus 3 more ungated `[TRACE]`/`[describe]` lines that should be gated (rows 6–11), and 3 unconditional FEM test helpers (rows 13–15).
- Uncommitted and most urgent: rows 1–7, all in the working tree.
- Test-only prints are lower severity (rows 16–28).
