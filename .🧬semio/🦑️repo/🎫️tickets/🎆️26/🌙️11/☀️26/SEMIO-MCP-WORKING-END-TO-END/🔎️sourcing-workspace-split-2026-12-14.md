# Sourcing workspace split (2026-12-14)

- Member `workspace` keys now point to the sourcing workspace (package `../..`, editor/viewer apps `../../../..`, component `../../..`).
- `🌎️hub/Cargo.toml`: removed the four sourcing members and the two sourcing app workspace deps, added `🧩️compositions/🪵️sourcing` to `exclude`.
- Sourcing `Cargo.toml`: added the missing `semio-s-artifact-stdio-semio` workspace dependency. The demonstrator depends on `semio-hub-sourcing` by path only, so nothing else needed fixing.
- Profile policy: owner `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` registered as `runtime`.
- Both sourcing tests pass (2/2).
- `🗂️workspaces/🦀️cargo` and `🎚️mode/🦀️profile` tests: 34 pass, 8 fail. The failures are in the preparation/memo source-extraction tests (`SyntaxError: Unexpected keyword 'export'`) and are unrelated to this change.
- Cargo.lock was not regenerated (no raw cargo run); the sourcing lock exists from HEAD. Run `repo cargo` lock if the first build reports drift.
- Backups: `🗑️generated/flight67-backup/sourcing-split/`.
