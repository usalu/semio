# Shooting browser component source-pin audit

The published release component cannot satisfy the current stage input pins: five of eight explicitly required native source files differ from its recorded source manifest. A fresh native component is required.

| Source | Recorded SHA-256 | Current SHA-256 |
| --- | --- | --- |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️asset/🦀️.rs` | `62c544338abfbba3c934e7414fa290b478eb15da545c47f253f1cc1a58a14de9` | `62c544338abfbba3c934e7414fa290b478eb15da545c47f253f1cc1a58a14de9` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎥️camera/🦀️.rs` | `4a105bc0ff20a59ec10c2c8b04e12eddad80430c8567bc8c5fa44757acc32eb3` | `4a105bc0ff20a59ec10c2c8b04e12eddad80430c8567bc8c5fa44757acc32eb3` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📷️shot/🦀️.rs` | `c11574117621b707792776484146072bafa1c738dece31ac864a3a45b635e23f` | `b9e2fb86bd888cd0d6e5cc13fac30a0a4e3e42e04ff26a619567cff124098a1e` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗂️selection/🦀️.rs` | `85a9479d3b8e9868155ef0aab9e6aef9e17230f210667453d0997b59da327698` | `85a9479d3b8e9868155ef0aab9e6aef9e17230f210667453d0997b59da327698` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🚪️io/💾️binary/🦀️.rs` | `31675823c05c9ad0fac35b4a375d788fb811dacba6328f107a34b117b36f8ae1` | `97de292a5a771206de2ce0f178a9f6be42e8908b5bad47c4a9436cac1132fef6` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs` | `c3607e6cc9babaf28edc1b7e6908dfdeb31d827d13c3ed0555023160ff925c67` | `b57995819906befda3c8ef7aaafa1162a5991b43af7d89c05331ba2ebea9f561` |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🎥️scene/🦀️.rs` | `1f6e9c832c3bbde55a798670e987849eee4f812e76fc6beccdea937eadb53cea` | `0866e892f29dee8e12c31ac4557bf44ffc637e034d3fb0a87e06db79e7af34ae` |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📏️world3d-modelling/🎯️interaction-options/🦀️.rs` | `e5ae80f8f30f626647fdeba91ccb6011837a5cd538451412d41a288f6a8844a8` | `28bfcaa4447432587a12407aaf458cf3b36ab555a224a291fef496b1c8170e4b` |

The published core SHA-256 is `826cf9f5ca744bf6164ac88f5f6826efad189d5682fe3d2ae27fd697e6dea23b`; its linked receipt names `shooting`, profile `release`, and source tree digest `d719180b8a08598bb6346ed7081b8e866b027452383b77c797d2a2fd217fd5ea`.
The installed Pages receipt SHA-256 is `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`, matching the pinned baseline.

The corrected producer PID 77260 was alive at the audit. This comparison checks the explicit source pins; it does not independently validate the complete source closure or the transpilation chain.

## Corrected producer admission and artifact search

The corrected producer run `20261230T183227321Z-77260-mihb8s` is alive and waiting for graph slice admission. Its log requested 4,345 MB, minimum 1,024 MB; the sampled gate reported 0 MB available above its 2,457 MB floor and a 141-second wait. The graph service reported it was alive and retained the plan. The capacity sample showed eight waiting requests and -2,093 MB headroom. The run already uses the Semio backend, workers off, one parallel task, and excluded dependencies. A supported lower-memory runnable saved-plan bypass was not established.

The managed products search found the release browser source manifest (02:18) and release component-model source manifest (02:01); each matched only three of eight current explicit source pins. The release descriptor emitter publication was dated 00:46; the newer 19:11 emitter publication was prototype mode. These timestamps do not establish current emitter validity.

## Fleet admission sample

Fleet host status reported zero free workers: 18 busy, four offline, one unknown, and 77 queued executions. Reporting executors were refusing for headroom, CPU/load or disk constraints. No currently eligible alternate host or verified same-source handoff was established. Local capacity reported 3,689 MB available, a 2,457 MB floor and -1,978 MB effective headroom. The existing producer remains the supported path while admission recovers.

## Admitted build snapshot

The producer finished the 68-owner graph selection and admitted compilation. The component driver admitted 548 crates and began the Cargo descriptor build. All eight required native Shooting source files were present with matching SHA-256 digests in the compiler input snapshot `c492092e3076`. The new native cylinder-import API was absent from that earlier snapshot. The receipt and replay checks still apply before installing any output.
