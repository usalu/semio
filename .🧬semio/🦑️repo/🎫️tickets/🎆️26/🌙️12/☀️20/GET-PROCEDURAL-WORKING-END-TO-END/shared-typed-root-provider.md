# Shared typed root provider restoration

The emitter cut ad243156e863 contained the shared-root implementation but omitted its module and public exports. Restored the two exact, SHA-verified coherent g1-m04 peer files after confirming live matched the older cut: contract root SHA-256 72d9e4c3ae7e490815b5db104004abe9960d41f234662c0ad6904a59860210db, shared-root implementation fa6ccac919bc6b8c49cf21adcb3b7b649153aec65c794f69095121f9011c4664.

The peer implementation uses the current captured recovery hook and selected child advancement; their signatures and the macro-generated field method exist in current sources. The contract package re-exports its retained_clone module and the value facade re-exports that module. Existing shared-root projection laws exercise funded clone, unique mutation and cancellation. The peer and live manifests matched, and inspection established no new dependency requirement.

Nightly parser-only checks passed for both restored files: runs 20261220T103742079Z-51005-tiav6e and 20261220T103742078Z-51006-mub1e5. These are syntax checks, not a Rust type check. A new component cut and native compilation are required to validate integration.


## Snapshot projection macro

Hub native run 20261220T143817890Z-64562-qdcd81 reported the snapshot-projection macro missing at the value facade. The current projection root and shared cursor each had no macro. Restored only the exact root macro from verified g1-m10 projection source SHA-256 a6f65307490a4e1aca0a3b9daf6a45a29bab06bf616d49b34d95bb1b3f99bcae. It implements RetainedClone with SharedRootCursor and SnapshotProjection with the funded OwnedFieldProjection. The current root already contains the separate SharedRootProjection module, so its live declaration is preserved; the peer separate file also contains a second macro and was not copied. Current owner exposes the methods and types the root macro names.

The existing SQLite-oracled single-definition source law failed before repair in 20261220T150438403Z-84175-zgnw7f and passed in 20261220T150525697Z-85513-vyfu5h (1 test, 4 assertions). Rust parser-only check 20261220T150525671Z-85514-fu9qzj passed. The native shared-root law and compiler type check have not run.

- Cargo refused the `2673d5c96858` cut with E0428 after 59 native artifact events. I had reapplied the earlier root macro without counting the peer’s relocated definition in the crate’s linked `🔗️shared-root` module. Removed my duplicate root hunk and verified the dedicated definition remained. The source law passed all four assertions, including its independent SQL validation (`20261220T164452629Z-19457-btvytu`, `20261220T164505744Z-19603-erfgu7`, `20261220T164524524Z-19787-s1y7id`). The canonical retry is `20261220T164532638Z-19860-jomw1k`. The source-cut check now counts both locations.
