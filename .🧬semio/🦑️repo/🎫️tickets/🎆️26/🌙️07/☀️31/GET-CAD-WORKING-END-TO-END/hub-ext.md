# hub-ext: extensions, hub-cad, stdio-cad, dev cad

Status: rows 20, 21 (hub-cad), 23, 28 confirmed; row 24 confirmed for the 4 extensions; row 22 (semio-hub-stdio-cad) compiles and 2 of 3 tests pass, the third fails only on the stale committed hub descriptor; the hub-cad-component descriptor is stale too. Both wait on stage's hub descriptor refresh.

## Runs and results (native, target dir cad-test-b, via admit.sh)
| Row | Target | Result |
|---|---|---|
| 20 | aec-building, spatial-shape, aec-building-structure, aec-building-energy (`cargo test --workspace`) | first run: unit tests pass (8/1/1/1), only `descriptor_is_fresh` failed (stale descriptor). After stage's refresh and `--no-fail-fast` rerun: all 4 exit 0 |
| 21 | `semio-hub-cad` (t9, one admitted run, grant 4000, CAD_CAP_MB=7800, CAD_OVER_PCT=200, -j 2) | 4 passed, 0 failed (includes the two fixed assembly tests) |
| 21/24 | `semio-hub-cad-component` | 1 test, `descriptor_is_fresh` fails: committed hub descriptor stale; waits on stage's hub descriptor refresh (not a code defect) |
| 22 | `semio-hub-stdio-cad` (t11, admitted, exit 101) | `registered_surfaces`: 2 passed, 1 failed. `the_hosted_kinds_and_activations_match_the_committed_descriptor`: assembly hosts 3 kinds (step, dwg, dxf), committed descriptor lists 10 rows (7 step, 2 dwg, 1 dxf) = stale descriptor; lib tests 0. Earlier attempts t9/t10 died in the capacity step / interrupted |
| 23 | dev cad `step_session` (native) | 4 passed (including rewritten API test and parry oracle) |
| 23 | dev cad `cargo check --target wasm32-unknown-unknown` | finished, BrowserSession port compiles |
| 28 | `python3 -I 🐍️.py` | 235 files, 881 texts, 823 translated, 0 defects (was 8) after stage's descriptor refresh |

## Root causes fixed
1. `semio-plugin-window-kits-rich` (E0521): table kit passed borrowed `picks.controller_id` to `ActionFactory::new(&'static str)`. `📊️table/🦀️.rs` now builds `ActionId::try_v1` directly; unused import removed.
2. `semio-s-artifact-stdio-dwg-editor-ac1018` (E0433): `semio-s-artifact-stdio-dwg-snapshot-drawing` was a dev-dependency but used in lib code. Moved to `[dependencies]`.
3. STEP editors cc1-cc5 (and cc6, removed by a peer) had a duplicate `import_media` (E0201). Removed the undocumented first copy in cc1-cc5.
4. `semio-hub-stdio-cad` and two other `PluginApp` consumers (`🧱️block`, `🗄️stdio/🧩️extensions/🧿️semio`) lacked `semio-framework-value`, which the `dyn_enum_close!`-copied `PluginApp` signatures name (E0433). Added the dependency to all three; a scan found no other consumer missing it.
5. Dev cad wasm BrowserSession and step_session test: fixed earlier (see previous revision of this report); now compile/pass.
6. Not mine, retried: E0463 (transient shared-target clash), peer's `acceptance_close_after` E0425, admit watchdog kill (6409 MB at -j 4; now -j 2 with the 4000/7800/200 settings).

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/{1,2,3,4,5}cc*/✏️editor/🦀️.rs`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/📦️packages/🦀️rust/Cargo.toml`, `🌎️hub/🧩️compositions/🧱️block/📦️packages/🦀️rust/Cargo.toml`, `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🧿️semio/📦️packages/🦀️rust/Cargo.toml`
- Earlier: dev cad `🦀️.rs`, `Cargo.toml`s and `step-session` test; hub-cad assembly test; fault-notice code renames; framework `🌉️call/🦀️.rs`.
- Ticket scripts: `hub-ext-run.sh`, `hub-ext-rerun{2..11}.sh`, `rust-native-j2.sh`.

## Open
- Hub descriptor refresh by stage (cad component and stdio-cad descriptors), then rerun `-p semio-hub-cad-component` and `-p semio-hub-stdio-cad` (one admitted run each, grant 4000, CAD_CAP_MB=7800 CAD_OVER_PCT=200, `rust-native-j2.sh`). No link exceeded the warden ceiling, so no admission-schema budget was declared.
- Delete `🗑️generated/hub-ext-*` logs when the ticket closes.
