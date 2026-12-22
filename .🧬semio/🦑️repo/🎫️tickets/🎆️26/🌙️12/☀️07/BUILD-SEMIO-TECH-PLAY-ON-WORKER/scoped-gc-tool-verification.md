# Scoped collector tool verification

The selected Warden collection `20261213T174646729Z-59171-dy0bz3` reached the post-collection check, where an empty tool selection meant the whole registry and ran unrelated preparation hooks. The ledger assigns `unit-cache` and `cargo-store` to Rust, and `source-snapshots` to host snapshot custody.

The schema now declares a narrow verification scope for explicit nonempty selections wholly within those three areas. It checks Cargo-home pins and verifies or repairs rustup, rust and every tool whose catalog locator is provisioned in the Cargo family: wasm-pack, wasm-bindgen and trunk. Whole, mixed and other selections retain the prior full verification and repair. Explicit `repo tools verify` is unchanged. The selected scope is used for both verification and repair, with truthful bilingual messages.

The regression compares the selected names against the actual tool catalog, independently checks set equality with SQLite, rejects unrelated micromamba, tectonic and node-native hooks, and retains full selection for unspecified or mixed areas. Red: `20261213T180002973Z-74424-r9qow4`. Final focused suite: `20261213T180131973Z-76253-l14gw3`, 11 tests and 45 assertions passed. No GC, process signal, promotion or power change was issued. A real collection remains untested.

Changed cache-GC `🛡️tool-pins/🧬️schema/🔣️.json`, `🛡️tool-pins/🟦️.ts`, `⌨️command/🟦️.ts` and `🧪️tests/🛡️tool-pins/🟦️.ts`.


## Graph-only follow-up

The ledger assigns `graph-inference` to the graph image and the selected-image route chooses only that image. Its explicit collection now uses the same conservative Rust/Cargo verification and pin checks as the bounded scope, avoiding unrelated tool hooks. Mixed or unknown areas still use the full registry check. The graph-only regression was red in `20261213T181324464Z-90578-z904j1`; the full suite passed 12 tests and 52 assertions in `20261213T181341745Z-90956-j9avzt`. No real collection, promotion, restart or process signal was performed.


## Hard Graph bundle

The six selected areas `graph-inference,graph-closures,graph-derived-nodes,graph-stat-index,graph-lock-closures,graph-generations` each declare the Graph owner and Graph partition. The bounded policy now includes all six, with the existing Cargo checks retained. Mixed and unknown areas continue to require full verification. The bundle regression was red in `20261213T183205384Z-10356-wa37r6`; the focused suite passed 13 tests and 62 assertions in `20261213T183216793Z-10540-csblp8`. No real collection, process operation or promotion was performed.


## Temporary bundle

The ledger assigns `scratch` and `test-sandbox` to native temporary trees, and `nx-tmp` and `rust-tmp` to scoped Rust temporary directories. The current background image-selection rule does not invoke a whole Rust postpass for that bundle; explicit foreground selection may still do so, so the existing Rust/Cargo pins and tool checks remain. The bounded policy now includes these four exact IDs; mixed and unknown selections retain full verification.

The bundle regression was red in `20261213T212208177Z-74271-1532yp`; the focused suite passed 14 tests and 75 assertions in `20261213T212219922Z-74387-jwq3wq`. No real collection, promotion or process operation was performed.
