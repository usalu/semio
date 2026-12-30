# 🚥️ One contract for every `repo` command

Type and table: `⌨️cli/🚥️outcome/` (crate `semio-framework-repo-outcome`: `🔣️.json` table, `🧬️schema`, `🦀️.rs`, shared cases, Rust test with the source law, Python oracle `python3 -I 🧪️tests/🐍️.py [--law]`). `M` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

## Table

| Exit | Key | English | German | Run again? |
|---:|---|---|---|---|
| 0 | done | done | erledigt | no |
| 1 | failed | failed | fehlgeschlagen | no |
| 2 | usage | usage error | Aufruffehler | no |
| 3 | refused | refused | abgelehnt | no |
| 4 | needs-consent | needs consent | Zustimmung nötig | after the person allowed |
| 5 | unproven | unproven | unbewiesen | no |
| 69 | unavailable | unavailable (platform, ledger, observation) | nicht verfügbar | no |
| 75 | deferred | deferred (queued, no capacity, declared restart) | zurückgestellt | yes |
| 124 | timed-out | timed out | Zeit überschritten | no |
| 130 | cancelled | cancelled | abgebrochen | no |

Foreign numbers, declared and not outcomes: agent hook protocol (2 blocks), replica daemon to its supervisor (74 waits), signal deaths (128+n).

## Language
`--language`, `SEMIO_LANGUAGE`, `LANGUAGE`, `LC_ALL`/`LC_MESSAGES`/`LANG`, operating system list; otherwise **both** languages. Change to the existing protocol `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔣️.json`: `withoutChoice.commands` `operatingSystemThenRefuse` → `operatingSystemThenEveryOffered` (refusal `none` goes away; TS, Go, Python oracle and vectors with it). A value that is not offered in `--language` or `SEMIO_LANGUAGE` stays a usage error (exit 2, printed in both).

## What changes meaning (producer and reader in the same step)

| Today | Becomes | Producer | Readers |
|---|---|---|---|
| parking: session queue full 75 | 75 | `⌨️cli/🧭️repo-cli/🏃️script-runtime/🅿️parking/🚪️door/🦀️.rs` | none special |
| parking: ticket not writable / queue unreadable 75 | 69 | same | tests of parking |
| runtime / workspace observation timeout 75 | 124 | `…/🏃️script-runtime/🦀️.rs:180,296` | front-door restart (restarts only on 75) |
| reinstall flight timed out 75 | 124; refused 75 → 3 | `…/🛂️admission/🔁️reinstall/🦀️.rs` + `🧬️schema/🔁️reinstall.json` | MCP front, launcher; owner a530e0098d4c0ed57 |
| land queued 3 → 75; refused 2 → 3 | | `📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts:104`, `🗃️staging/⌨️command/🦀️.rs` | `🚉️land/🔬️gates/🟦️.ts:226,283,286`, land tests |
| test-file "incomplete" 3 | 75 without grant, 5 with moved sources; refused 2 → 3 | `🔬️test-file/🏃️native/⚖️law/🦀️.rs:321`, `🔬️test-file/**` | land gates, `stage test`; owner a1ba94a76467b27a5 |
| inputs read check unproven 3 → 5 | | `📥️inputs/🔭️read-oracle/🚪️cli/🟦️.ts:44` | its tests |
| serve timeout 3 → 124 | | `🛰️serve/⌨️command/**` | `serve` callers, tests |
| execution-status refused 1 → 3 | | `⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs` | its tests |
| "cannot observe cancellation" 2 → 69 | | `⌨️cli/🚪️entrypoint/🦀️.rs:163-228` | snapshot/inventory parents (`📸️snapshot/**`, they read 2 and 75) |
| units deferred 2 → 75 | | `🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:89` | scheduler (owner a751a5ae56419227a) |

## Derived from the one type
- `CliError::outcome()` in `⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs`; `run_selected`/`run_captured` in `🚀️run-and-projection/🦀️.rs`.
- Help: `Outcome::table(voice)` in the `repo help` pages (`📖️help/**`).
- MCP result: field `outcome` (key), `ok` = done, `retry`; schema `🔌️mcp/🧬️schema/🏗️build-surface.json`, `🏗️build-surface/🦀️.rs:394`, `🔨️build-runner/🦀️.rs:254`. Parameter text "refuses when none resolves" → "prints both".
- `EXIT_OK/ERROR/USAGE/CANCELED` in `📡️event-stream/🦀️.rs:135-141` go away.

## Readers of exit codes checked and unchanged
Front-door restart and `🧷️format-stamps/🔄️reexec` (75), remote-execution sidecar/agent (75), replica supervisor (0/74/75), consent (4), cargo lease/GC TypeScript (130), snapshot workers (75).

## Documents
`📓️build-guide.md` (exit table, both languages), `📚️library/README.md`, skills and `.claude` settings (no exit-code rule found there).

## Wiring after "install captured"
Workspace member and `Cargo.lock` entry for the crate; dependency lines in the crates that convert; then the conversion, crate by crate, compiled with `ntc.sh`.

## Every source that still states a bare number or one language (law output)

```
exit: ⌨️cli/📡️event-stream/🦀️.rs:135
exit: ⌨️cli/📡️event-stream/🦀️.rs:137
exit: ⌨️cli/📡️event-stream/🦀️.rs:139
exit: ⌨️cli/📡️event-stream/🦀️.rs:141
exit: ⌨️cli/🚦️dispatcher/🦀️.rs:21
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:42
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:57
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:71
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:163
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:168
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:173
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:177
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:183
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:189
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:196
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:200
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:213
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:228
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:239
exit: ⌨️cli/🚪️entrypoint/🦀️.rs:247
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:34
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:242
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:243
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:251
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:254
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:255
exit: ⌨️cli/🧭️repo-cli/🦀️.rs:287
exit: ⌨️cli/🧭️repo-cli/🎮️command-framework/🦀️.rs:502
language: ⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph.rs:62
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:624
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:628
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:632
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:799
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:809
exit: ⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:924
exit: ⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs:123
exit: ⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs:129
exit: ⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs:140
language: ⌨️cli/🧭️repo-cli/📖️help/🏭️catalogue/🦀️.rs:155
language: ⌨️cli/🧭️repo-cli/📖️help/🏭️catalogue/🦀️.rs:156
exit: ⌨️cli/🧭️repo-cli/🚦️verbs/📦️export/🦀️.rs:42
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs:31
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs:45
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs:76
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs:79
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs:97
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:156
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:197
language: ⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:228
exit: ⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs:153
exit: ⌨️cli/🧭️repo-cli/🪪️session/🦀️.rs:269
exit: 🎛️dashboard/🌀️daemon/🧠️supervisor/🦀️.rs:47
exit: 🎛️dashboard/🌀️daemon/🧠️supervisor/🦀️.rs:48
language: 🎛️dashboard/🎛️console/🦀️.rs:8
language: 🎛️dashboard/🎛️console/🪟️view/🦀️.rs:227
language: 🎛️dashboard/🎛️console/🪟️view/🦀️.rs:228
language: 🎛️dashboard/🎛️console/🪟️view/🦀️.rs:229
language: 🎛️dashboard/🎛️console/🪟️view/🦀️.rs:231
language: 🎛️dashboard/🏛️repo-domain/🦀️.rs:454
language: 🎛️dashboard/🏛️repo-domain/🦀️.rs:602
language: 🎛️dashboard/📚️inventory/🦀️.rs:449
language: 🎛️dashboard/🔌️plugin-registry/🦀️.rs:14
language: 📚️library/⚖️laws/🧰️direct-tool-declarations/⌨️command/🦀️.rs:141
language: 📚️library/⚖️laws/🧰️direct-tool-declarations/⌨️command/🦀️.rs:143
language: 📚️library/⚖️laws/🧰️direct-tool-declarations/⌨️command/🦀️.rs:146
language: 📚️library/⚖️laws/🧰️direct-tool-declarations/⌨️command/🦀️.rs:148
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:149
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:172
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:175
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:178
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:180
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:187
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:194
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:201
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:204
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:207
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:210
language: 📚️library/⚖️laws/🧰️direct-tool-spawn/⌨️command/🦀️.rs:212
exit: 📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership/🏃️worker/🦀️.rs:57
exit: 📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership/🏃️worker/🦀️.rs:62
exit: 📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧭️ownership/🏃️worker/🦀️.rs:63
exit: 📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs:141
exit: 📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs:147
exit: 📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs:149
exit: 📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🦀️.rs:162
language: 📚️library/🎛️commands/🏭️generate/🧬️plugin-glue/🦀️.rs:25
language: 📚️library/🎛️commands/🏭️generate/🧬️plugin-glue/🦀️.rs:44
language: 📚️library/🎛️commands/📚️examples/🦀️.rs:76
language: 📚️library/🎛️commands/🛠️cpp/🦀️.rs:101
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:53
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:80
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:84
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:85
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:93
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:97
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:98
language: 📚️library/🎛️commands/🧬️schema/🕸️runtime-graph/🦀️.rs:99
language: 📚️library/🎛️commands/🧹️code-style/🦀️.rs:131
language: 📚️library/🏗️build/🦀️.rs:112
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:47
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:65
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:69
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:70
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:81
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🦀️.rs:89
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:567
exit: 📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/📣️output/🦀️.rs:131
language: 📚️library/🏗️build/⏱️profile/🦀️.rs:184
language: 📚️library/🏗️build/⏱️profile/🦀️.rs:185
language: 📚️library/🏗️build/⏱️profile/🦀️.rs:189
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🦀️.rs:20
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🦀️.rs:21
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🦀️.rs:103
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🦀️.rs:104
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🏅️ranking/🦀️.rs:50
exit: 📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🏅️ranking/🦀️.rs:52
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:172
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:176
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:182
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:186
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:195
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:197
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:199
exit: 📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/supervisor.rs:73
exit: 📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🦀️.rs:12
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:85
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:95
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:184
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:487
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:1303
exit: 📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs:1321
language: 📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/⌨️command/🦀️.rs:156
language: 📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/⌨️command/🦀️.rs:157
language: 📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/⌨️command/🦀️.rs:159
exit: 📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/🦀️.rs:44
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:60
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:62
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:65
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:67
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:68
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:69
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:70
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:80
exit: 📚️library/🏗️build/📥️source/🔬️observation/🦀️.rs:86
exit: 📚️library/🏗️build/📸️snapshot/📋️inventory/🦀️.rs:410
exit: 📚️library/🏗️build/📸️snapshot/📋️inventory/🦀️.rs:411
exit: 📚️library/🏗️build/📸️snapshot/📋️inventory/🦀️.rs:412
exit: 📚️library/🏗️build/🔒️leases/⌨️command/🦀️.rs:137
exit: 📚️library/🏗️build/🔒️leases/⌨️command/🦀️.rs:142
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:96
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:98
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:102
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:106
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:107
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:108
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:109
exit: 📚️library/🏗️build/🔧️tools/🐙️semio/🔑️action-key/🦀️.rs:110
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:101
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:102
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:161
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:162
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:180
exit: 📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs:181
exit: 📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🚪️worker/🦀️.rs:72
exit: 📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🚪️worker/🦀️.rs:80
language: 📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🚪️worker/🦀️.rs:84
language: 📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs:222
language: 📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs:224
language: 📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs:231
language: 📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs:234
exit: 📚️library/🏗️build/🔬️test-file/🧾️fleet/🦀️.rs:59
exit: 📚️library/🏗️build/🔬️test-file/🧾️fleet/🦀️.rs:60
exit: 📚️library/🏗️build/🔬️typecheck/⚙️compiler/🦀️.rs:138
exit: 📚️library/🏗️build/🔬️typecheck/⚙️compiler/🦀️.rs:166
exit: 📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command/🦀️.rs:111
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:105
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:109
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:133
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:144
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:187
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:195
exit: 📚️library/🏗️build/🕸️graph/🔍️projection/📡️worker/🦀️.rs:198
exit: 📚️library/🏗️build/🗂️queries/current_plan.rs:264
language: 📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs:120
language: 📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs:131
exit: 📚️library/🏗️build/🚉️land/🗃️staging/⌨️command/🦀️.rs:254
exit: 📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs:103
exit: 📚️library/🏗️build/🚢️fleet-status/⌨️command/🏷️hostname/🦀️.rs:136
exit: 📚️library/🏗️build/🚢️fleet-status/📝️worker-report/🦀️.rs:80
exit: 📚️library/🏗️build/🚢️fleet-status/📥️readers/🧭️native/🦀️.rs:129
language: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:272
language: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:280
exit: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:282
exit: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:289
exit: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:294
language: 📚️library/🏗️build/🚦️rustc-gate/🦀️.rs:305
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:96
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:99
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:104
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:106
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:110
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:122
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:123
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:124
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:131
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:135
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:144
exit: 📚️library/🏗️build/🚧️limits/⌨️command/🦀️.rs:145
exit: 📚️library/🏗️build/🚧️limits/📁️inventory/🦀️.rs:254
exit: 📚️library/🏗️build/🛫️prelaunch/🦀️.rs:359
exit: 📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs:202
exit: 📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs:246
exit: 📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs:247
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:132
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:155
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:173
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:178
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:182
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:184
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:199
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:211
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:219
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:228
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:247
exit: 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs:250
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:47
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:74
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:120
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:123
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:124
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:140
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:202
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🏃️exec/🦀️.rs:213
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:382
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:412
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:559
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:566
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:606
language: 📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs:607
language: 📚️library/🏗️build/🧩️units/🐍️python/🏃️execution/🦀️.rs:77
language: 📚️library/🏗️build/🧩️units/🐍️python/🏃️execution/🦀️.rs:181
language: 📚️library/🏗️build/🧩️units/🐍️python/🏃️execution/🦀️.rs:182
language: 📚️library/🏗️build/🧩️units/🐹️go/🏃️execution/🧭️context/🦀️.rs:113
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:197
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:200
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:202
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:203
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:204
exit: 📚️library/🏗️build/🧩️units/📁️inventory/🦀️.rs:213
language: 📚️library/🏗️build/🧮️task-model/🗓️dry-run/🎯️affected/🦀️.rs:182
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:26
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:27
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:33
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:38
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:40
exit: 📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs:66
exit: 📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs:24
exit: 📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs:26
exit: 📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs:91
language: 📚️library/🏗️build/🧹️cache-gc/📋️status/⌨️command/🦀️.rs:126
exit: 📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs:180
exit: 📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs:194
exit: 📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs:195
exit: 📚️library/🏗️build/🩺️preflight/⌨️command/🦀️.rs:217
exit: 📚️library/🏗️build/🪂️runs/⌨️command/receipt.rs:22
exit: 📚️library/🏗️build/🪂️runs/⌨️command/receipt.rs:28
exit: 📚️library/🏗️build/🪂️runs/⌨️command/receipt.rs:32
language: 📚️library/🔍️discovery/🧩️semantic-census/🧩️package-adapter/🦀️.rs:82
language: 📚️library/🔍️discovery/🧩️semantic-census/🧩️package-adapter/🦀️.rs:88
language: 📚️library/🔍️discovery/🧾️schema-scope-catalog/🧰️schema-commands/🦀️.rs:143
language: 📚️library/🔍️discovery/🧾️schema-scope-catalog/🧰️schema-commands/🦀️.rs:148
language: 📚️library/🔍️discovery/🧾️schema-scope-catalog/🧰️schema-commands/🦀️.rs:266
language: 🔌️mcp/🚀️entrypoint/🦀️.rs:217
language: 🔗️graphql/🗄️fs-context/🎯️goal-and-file-support/🦀️.rs:16
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:18
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:20
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:43
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:47
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:51
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:59
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:62
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:77
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:82
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:90
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:91
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:96
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:104
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:123
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:129
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:131
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:132
language: 🔗️graphql/🗄️fs-context/🔄️management-sync/🦀️.rs:140
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:293
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:301
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:303
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:307
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:481
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:493
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:496
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:510
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:515
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:517
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:523
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:525
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:527
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:537
language: 🔗️graphql/🗄️fs-context/🔌️repo-context-port/🦀️.rs:544
language: 🖥️server/🎛️coordinator/🚀️clock-ids-and-main/🦀️.rs:49
exit: 🖥️server/🎛️coordinator/🚪️entrypoint/🦀️.rs:13
language: 🚀️launcher/📥️install/🦀️.rs:99
language: 🚀️launcher/📥️install/🦀️.rs:100
exit: 🚀️launcher/📥️install/🦀️.rs:111
exit: 🚀️launcher/📥️install/🦀️.rs:116
language: 🚀️launcher/📥️install/🦀️.rs:164
language: 🚀️launcher/📥️install/🦀️.rs:165
exit: 🚀️launcher/📥️install/🦀️.rs:166
exit: 🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs:263
language: 🧪️test/🏃️runner/🦀️.rs:266
exit: 🧪️test/🏃️runner/🦀️.rs:267
language: 🧪️test/🏃️runner/🦀️.rs:273
exit: 🧪️test/🏃️runner/🦀️.rs:274
language: 🧪️test/🏃️runner/🦀️.rs:280
exit: 🧪️test/🏃️runner/🦀️.rs:281
exit: 🧪️test/🏃️runner/🦀️.rs:288
exit: 🧪️test/🏃️runner/🦀️.rs:293
language: 🧪️test/🏃️runner/🦀️.rs:339
exit: 🧪️test/🏃️runner/🦀️.rs:340
exit: 🧪️test/🏃️runner/🦀️.rs:343
```
