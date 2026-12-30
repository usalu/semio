# Jack editor UTF-8 release gate

The release editor package owned by `🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/Cargo.toml:wasm-package` published a 2,994,554-byte WebAssembly file with SHA-256 `9517b01ae6f1634db56ea8d7cd2a242c6ad83b0d4ddae102d552be90aa931d46`. Each reproduction initialized that exact package through its JavaScript binding and passed the ASCII control before the UTF-8 operation trapped.

| Operation | Exact failing Repo run | Expected result |
| --- | --- | --- |
| Select the token from a continuation byte | `20261228T051941294Z-99795-jgmjto` | Select `café` |
| Set a range from a continuation byte | `20261228T051941022Z-99796-asp1zj` | Select `é` |
| Select at the end of a word with an invalid atomic span | `20261228T052011645Z-1316-85bb1y` | Select `cafés` |
| Edit with a start column inside a multibyte character | `20261228T052125597Z-5238-lww1i8` | Produce `RETURN cafX` |
| Extend a selection vertically into a multibyte character | `20261228T052125614Z-5239-8w6hxv` | Select only the line break |
| Replace text with a document where the old range ends inside a character | `20261228T052125665Z-5240-kgvn04` | Select `caf` |

Stage `lm` normalizes supplied offsets to valid UTF-8 boundaries, validates selectable spans and keeps selection valid after text replacement. Its line/column conversion retains byte columns and snaps offsets that split a scalar to its start. The independent language-neutral SQLite and Ajv fixture check passed 12 assertions. Focused native tests are now running through staged Repo Cargo `20261228T052721806Z-22672-latpbm`. Its first observed native phase found absent locked crates and entered the shared registry fetch. The small standalone geometry check has its own 256 MB Repo reservation request `20261228T052900548Z-27176-wxi0ai`. [Stage fixture and command](editor-utf8-boundary-stage.md)

Candidate `lo` combines the verified site sources and these five editor files. It also integrates the concurrent local-session producer correction. The replacement producer supplies the complete authored catalog and declared topic contributions to the closure validator and passes the verified subset separately. The test distinguishes the selected component from a component that does not own the playground. Candidate `ln` caught a test setup that assigned the same playground to both manifest stubs. The corrected `lo` fixture passed. The source-proof path continues to validate the held models and snapshot.

`lo` is pinned at `14e16313d575bee46f534ffde675b05829c5a8a3ffdd6d7c33599c670e429df8`. Repo managed overlay `20261228T052631199Z-20398-1hc5f6` verified 72 exact staged files and five deletions through 76 tests and 320 assertions, and ran the direct held-source production proof. The rebased landing plan `20261228T052721519Z-22671-7wh7do` verified 71 pending writes, one already-live file, five deletions and a 249-unit maximum stage path. The earlier continuation was cancelled before it created a landing stage.

Replacement continuation `20261228T052747352Z-24175-mhxs5u` waits for the verified Bun locks, preview source landing and focused editor tests. The landing guard requires both named native test successes and a two-passed summary. It rechecks current bases before preparing the Repo landing, verifies live bytes after landing, runs the normal live release editor producer and then reruns all six reproductions. Each probe checks package ownership and verifies its input bytes were stable. The continuation also verifies the six probes all used the same rebuilt Wasm digest and rechecks the exact landed source.

The currently staged Pages build predates this candidate. The UTF-8 fix still needs the native test result, the live release editor artifact and passing Wasm reproductions.
