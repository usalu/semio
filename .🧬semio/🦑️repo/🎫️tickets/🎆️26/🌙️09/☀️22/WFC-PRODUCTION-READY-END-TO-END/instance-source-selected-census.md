# Mounted instance selected source census

The source selector initially measured the restored but duplicated mounted app WASI closure at 13 files / 261,824 bytes / 3,389 active lines against 32 / 262,144 / 4,000. Its host-test closure could not resolve the local description fixture. The existing members owner was already a direct dependency with both public modules wired; its archive implementation differs from the restored local source only in imports, public visibility and test placement, and its description differs only by its explicit protocol import. The existing archive integration test targets that owner and description tests and fixture remain there.

The live mounted caller was changed only to import those two existing owners. Tool-run ownership was coordinated with the independent editor. The three duplicate files that had just been restored were removed only after checking their original peer hashes. This reinstates the earlier domain split and retains the actual test owners.

The actual source selector, normalized wasm32-wasip2 and representative aarch64 macOS test cfg with no optional features, reported:

| Unit | cfg | Files | Source bytes | Active lines | Embedded files / bytes |
|---|---|---:|---:|---:|---:|
| instance-app lib | WASI | 11 | 240,947 | 3,010 | 0 / 0 |
| instance-app lib | host test | 13 | 245,361 | 3,132 | 1 / 1,113 |
| instance-members lib | WASI | 10 | 105,839 | 1,374 | 0 / 0 |
| instance-members lib | host test | 11 | 108,462 | 1,413 | 1 / 1,964 |
| archive integration test | host test | 1 | 7,750 | 136 | 2 / 2,634 |

Runs: app 20261229T185430435Z-55167-myecpt; members 20261229T185457281Z-63569-efnf1j; integration 20261229T185457280Z-63570-whjm2j. All reported zero generated Rust sources. These are selected source counts under representative cfg, not a held Cargo graph or compilation; concurrent edits or different features can change counts. No compiler was run.
