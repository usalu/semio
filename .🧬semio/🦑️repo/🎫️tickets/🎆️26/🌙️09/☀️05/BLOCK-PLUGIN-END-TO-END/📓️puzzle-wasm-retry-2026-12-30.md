# Puzzle Wasm retry after the first compile

The failed managed run was 20261230T030206540Z-68593-8opn2b. Its closed WASI attempt processed 1,392 units and linked zero components. The outer run exited with status 1 before either browser consumer command. The first status sample showed a staging phase. The subsequent attempt diagnostics established that it was handling a failed compile.

| Actual issue | Current source and evidence |
| --- | --- |
| glTF model schema E0432 for is_literal_resource_path | The current canonical glTF URI module defines the function and the snapshot IO facade reexports it to the schema crate. The live definition was written at 03:36 UTC, after the failed run began its immutable capture. Source and reexport verified in 20261230T050213773Z-35674-bg1zis. The fresh compile is pending. |
| Procedural 3D configuration E0015 for three preview camera defaults | The canonical constant defaults now use the same three literal values through const functions. Source assertions passed 20261230T050213255Z-35528-l1vctt. The Rust regression and release compilation remain pending. See [procedural preview defaults](procedural-preview-const-defaults.md). |
| Puzzle2D SQLite snapshot E0631 | The optional paged UTF-8 cell uses a closure for trait-object coercion. Independent SQLite storage tests passed 20261230T050218911Z-37203-uyozea and 20261230T050202847Z-32786-jhz6oh. The Rust regression and release compilation remain pending. See [Puzzle2D snapshot correction](📓️puzzle2d-snapshot-e0631.md). |
| DWG snapshot constraints and PDF mutation family 7 | Both attempt entries say admission tempfail and NOT RUN. They timed out at compiler-memory admission. The error attribution footer associates the glTF diagnostic with DWG even though the actual diagnostic identifies the glTF schema crate. Neither of these two units has a demonstrated source error. |

The replacement Puzzle run 20261230T050309577Z-49719-uptcvb requests a fresh managed 1,792 MB grant. Its first admission observation correctly placed the existing Block request ahead of it. Strict run 20261230T050334661Z-55541-e9wmej and optional Puzzle2D run 20261230T050334661Z-55542-v33tq6 are now waiting on the new Puzzle release. Early Block run 20261230T043851947Z-98806-ibb7vc is still attached to Block stage 20261230T031458085Z-16429-e2p08y.

The installed runnable Pages proof remains the verified receipt 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d. The failed compile published no new browser component or site.
