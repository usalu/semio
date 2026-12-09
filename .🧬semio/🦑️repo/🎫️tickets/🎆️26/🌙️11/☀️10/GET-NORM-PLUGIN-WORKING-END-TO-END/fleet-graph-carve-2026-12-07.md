# Fleet readers and graph producer carve 2026-12-07

## Verdict

Both crates are inside the Rust source boundary and the carve is landed (19 files). The native install still fails, now at the next crate over the law: `semio-framework-repo-schema-parsers` (14 files, 265,149 of 262,144 bytes, 101 percent, install unit 283 of 466). `repo components --help` exits 2 on the installed binary until the install completes.

## Fleet status readers

The owner's split into the facade and six sub-crates (context, fleet, fleet-contract, workers, replica, signals, build-state) was already in the tree and every build unit is at or below 77 percent. It did not compile, and the registration was partial. Fixed and landed:

- `reader-context` used `semio_framework_schema_validator` without declaring it: manifest dependency plus the root `Cargo.lock` edge.
- Mounted `collect` functions (sealed drift, rates) were `pub(crate)` across the new crate boundary: now `pub`.
- The replica backlog collectors (`backlog`, `lag`, `tail`, `gaps`, `published_heads`) are opened through a public `replica::native::collect` module, used by the facade and the workers crate. The shared-worktree sources are untouched (editing them tripped the `limits` gate).
- `unitLimits` test rows for the four fixture-heavy test units: core 1,572,864, workers 983,040, fleet 458,752, readers 327,680 bytes.
- Not landed by me: `📋️build-owners.json` (a peer registered the seven rows first). `🧰️framework/Cargo.toml` was left out on purpose: its `Cargo.lock` is stale for many crates and staging it fails the `limits` gate, so the new members are in the root workspace only.

## Graph producer

- Embedded shared documents (descriptor 135 KB, generations 54 KB, writers 39 KB, build policy 25 KB, cache policy 21 KB, custody 14 KB, members, retirement, roster) replaced by a generated runtime subset `🧬️schema/🗜️runtime/🔣️.json` (16.6 KB) with TypeScript generator and an equality test per value (`🧪️tests/🗜️runtime/🟦️.ts`, passes with the pinned bun). Build closure 426,497 to about 156,000 bytes, 60 percent, so no crate split was needed. The test unit is about 93 percent because one test embeds the full generation schema.
- `targets.rs` did not exist anywhere (lost store, git history, conflict ledger searched), although `🦀️.rs` and `assembly.rs` already used it: the crate could not compile. It was ported from the TypeScript target policy (`🎯️target-policy`) and build modes.

## Parity of the target inference (Rust side is a port)

The shared language-agnostic fixture is the existing closed corpus `🎯️target-policy/🧪️tests/🔣️.json` (schema-closed, TS and Python oracle). TypeScript: 11 tests pass (pinned bun). Rust: `🧪️tests/targets.rs` runs name predicates, uncached and verify rules, class lookup and refusals, exclusions, replay decisions and output admission against the same corpus: 4 of 4 pass, plus the 14 lib tests. Known differences, by design: explicit-input conflicts are treated conservatively (full inputs kept, never narrower than the portable key); a cache claim whose key needs a command closure is withdrawn; conflict, selection and execution-kind cases of the corpus are not ported.

## Other fixes needed for `check -p semio-framework-repo-cli`

Both outside the carve but blocking: `cargo-capture` `graph::resolve` was `pub(crate)` (used by `cargo-receipts`), and the `verbs` root did not re-export `publish`, `components` and `release` that the command tree uses. Both are one-line fixes, landed.

## Verification

- `repo stage cargo ... check -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-graph-producer -p semio-framework-repo-cli`: exit 0.
- `repo land`: all gates passed, applied 19 changes. The apply verification printed "caching/🔣️policy.json no longer has the landed content" (a peer rewrote it at 07:30); afterwards every staged file equals the live file, including the `unitLimits` rows.
- `SEMIO_AGENT=norm-maintenance SEMIO_OFFLOAD=distribute repo run repo-mcp:install`: exit 1 at source admission, crate `semio-framework-repo-schema-parsers` over by 3,005 bytes. Largest files: `🧱️unowned/🔣️.json` 47,779 (a registry read once by `load_unowned`), `🎯️projection` 39,628, `🧾️parser-render` 38,368. A runtime subset or minified generated copy of the registry, or moving `🧱️unowned` into its own crate, clears it; more crates may follow because admission stops at the first overflow.

## Notes

- The stage lived in the scratchpad (`.../scratchpad/g`) because stage trees under the ticket folder exceed 256 characters.
- `repo stage lock` was not usable: it re-locks 241 workspaces. Locks were hand-edited (one dependency edge in the root `Cargo.lock`).
- Scripts kept: `fleet-graph-carve/measure.py`. Generated output in `🗑️generated/fleet-graph-carve/` removed.
