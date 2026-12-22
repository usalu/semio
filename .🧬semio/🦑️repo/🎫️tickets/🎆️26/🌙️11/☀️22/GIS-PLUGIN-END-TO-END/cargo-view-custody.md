# Cargo workspace views were collected while in use (2026-12-22)

**Symptom.** The MCP host build stopped at 958 of 1145 units with `the compiler unexpectedly panicked` ("expecting a current working directory to exist") and `could not parse/generate dep info`.

**Cause.** A closed Cargo command runs inside a generated view, `.cache/w/<digest>`. `repo cache gc` (run `20261222T012624717Z-88964-vv7fy7`) logged `Removing cargo-closure/be8de550c4: unused for 1 hours` while the build was compiling from it. The collector takes a unit's age from the regular files in it; reusing a view refreshed only the directory and its marker, so every view looked unused one hour after it was created.

**Fix.**
- `🦀️cargo-closure/🟦️.ts`: a view records each process that uses it (`.semio-holders/<pid>.lock/owner`), reuse refreshes a regular file, and the module's own collection skips held views.
- `🧾️ledger/🔣️policy.json`: the `cargo-closure` area carries `guard: snapshot`, which is checked when scanning and again right before removal.
- `🧹️cache-gc/🏃️runner/🟦️.ts`: a unit that is a plain file (the `.complete` marker) has no holders instead of being unreadable, which would have kept it forever.

**Checked.** `view-custody.test.ts` passes, and reproduces the deletion when the guard is removed. Ledger 18 pass. Cargo closure 14 pass, 1 fail (digest expectation after the test edits the root manifest; digest code untouched). GC suite 33 pass, 1 fail (store deduplication; untouched). `snapshot-guard/🟦️.ts` cannot load: its `namespace.json` was never committed.
