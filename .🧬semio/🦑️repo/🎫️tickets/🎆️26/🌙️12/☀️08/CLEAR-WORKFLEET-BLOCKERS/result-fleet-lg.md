# Lane LG: `repo fleet status --json` panic in `lag/🦀️.rs:100`

## Reproduction
`repo fleet status --json` (summary) exits 0 and prints no panic. The panic needs the detail path:
`SEMIO_LANGUAGE=en repo fleet status --detail --json` (also `--origin=g1-m08 --json`, `--origin=g1-m09 --json`) prints the document but its stderr carries:

    thread '<unnamed>' panicked at ...fleet-status/📥️readers/🌊️backlog/🧭️native/../../../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/⌛️lag/🦀️.rs:100:97:
    called `Option::unwrap()` on a `None` value

Col 97 is `definitions["NativeReplicaHeadPolicy"]["const"]["maximumInputBytes"].as_u64().unwrap()` in `read_published_heads`.

## Root cause (not origin data)
The shared-worktree lag module is mounted into the fleet-status crate, so `super::super::SCHEMA` is the compact runtime subset `fleet-status/🧬️schema/🗜️runtime/🔣️.json`, not the full schema. The subset list `FLEET_RUNTIME_DEFINITIONS_V1` lacked `NativeReplicaHeadPolicy` and `NativeReplicaHeadRequest` (line 106 would panic next), and also `NativeReplicaTailPosition/TailRequest/GapRequest` that `📜️tail/🦀️.rs` dereferences in `validator()` (`expect` on compile). The existing guard test only scanned the fleet-status core folders, never the mounted shared-worktree sources, so the drift went unseen. Missing or partial origin records are handled already (absent head -> `None`, invalid head -> `declined`); g1-m09 only exposed the path because `--origin` and `--detail` request heads.

## Fix
- `fleet-status/🧬️schema/🗜️runtime/🟦️.ts`: added the five definitions to `FLEET_RUNTIME_DEFINITIONS_V1`; regenerated `🔣️.json` with the generator (`repo tools exec --light bun -- .../🟦️.ts`), 55719 -> 57214 bytes. No TS twin of the lag computation uses this subset.
- `fleet-status/🧪️tests/🗜️runtime/🟦️.ts`: two new tests: the shared backlog Rust sources (lag, tail, backlog) may only dereference definitions the subset carries; head/tail definitions present and closed over their `$ref`s. Result: `bun test` 6 pass, 0 fail (run under `repo tools exec`).
- `fleet-status/📥️readers/🌊️backlog/🧭️native/🦀️.rs`: Rust `#[cfg(test)]` tests through `published_heads`: empty request (reaches the policy line), origin with no records (heads or declined, never panic), partial head record (`declined`).

## Status of compile: PENDING
The Rust edit changes the embedded JSON, so the running `repo` binary keeps panicking until it is rebuilt. `repo cargo` triggered a self-reinstall that died with SIGKILL (lane IN's area), so no Rust test ran. The test code uses only `serde_json`, `std`, and the existing `collect::published_heads`. To verify when the install is healthy:
`repo cargo --store=shared --configuration=prototype -- test -p <crate of 📦️packages/🦀️rust/Cargo.toml> published_heads`; then re-run `repo fleet status --detail --json` and expect empty stderr.

## Update: compile and tests after install d32a3d233e47
- Crate hosting the edited file is `semio-framework-repo-fleet-status-reader-replica` (not `fleet-status` or `-readers`; those filters matched 0 tests).
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-fleet-status-reader-replica --lib native::tests`: 3 passed, 0 failed (policy carried by the runtime schema; origin without records; partial head record gives `declined`). No fixes were needed. The missing-origin case returned the accepted result without panic.
- Installed generation d32a3d233e47 already carries the schema-subset fix: `SEMIO_LANGUAGE=en repo fleet status --detail --json` exits 0 with empty stderr (it panicked before). No further install is needed for this fix.
- Logs under `🗑️generated/fleet-lg/` were deleted.
