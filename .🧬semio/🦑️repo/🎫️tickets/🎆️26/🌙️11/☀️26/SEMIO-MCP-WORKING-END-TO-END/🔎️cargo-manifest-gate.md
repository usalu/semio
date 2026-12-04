# Cargo manifest gate before the graph read

## Problem
`repo run` spent about 35 min reading the project graph and then failed on a plain manifest error (a crate inherited `{ workspace = true }` for a dependency the root `Cargo.toml` did not declare yet). See `🔎️catalog-silent-exit.md`.

## Implementation
- Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🚧️manifest-gate/`: `🟦️.ts` (`cargoManifestGateV1`), `🧬️schema/🔣️.json` (policy, bilingual texts, stamp schema), `🧪️tests/`.
- Hook: `🏗️build/🧭️invocation/🏃️run/🟦️.ts`, `runInvocationV1`, right after the non-task-command early return and before `requestInvocationPlanV1` (the graph read). Skipped for nested runs that carry a plan handoff. Applies to `run`, `run-many`, `affected`. A failure prints the bilingual text, sets exit code 1 and returns; nothing is planned.
- Check: `cargo metadata --no-deps --offline --format-version 1 --manifest-path <workspace>/Cargo.toml` for each workspace manifest in the root closure (derived by the existing `manifestClosureV1`, manifests alone). Cargo is called through a port; the default port uses the repository tooling `runProbe("cargo", ...)` (captured output, budget 120 s, cancellation checked before each call and during the settle pause).
- Stamp: key = sha256 of the closure's manifest digests and listing digests; stored under `machinePathV1(root, ".cache", "cargo-manifest-gate")`, i.e. the machine state of the original checkout. Written only after a passing check; an edited, added or removed manifest changes the key. When the closure cannot be derived from manifests alone, Cargo stays the authority and nothing is stamped.
- Failure: names the offending manifest (taken from Cargo's `failed to parse manifest at` line, repository-relative, else the workspace manifest) and Cargo's message (cut at 2000 chars), en and de joined by ` | `: `Cargo manifest refused: <manifest>: <message> | Cargo-Manifest abgelehnt: ...`.
- Settle: a first failure waits 10 s (policy `settleMilliseconds`), recomputes the manifest snapshot and re-checks once; only a second failure refuses.

## Tests
`repo test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🚧️manifest-gate/🧪️tests/🟦️.ts`: 5 pass.
- Language-agnostic fixtures `🧪️tests/🧫️fixtures/🔣️cases.json` (valid workspace, missing workspace dependency); each is also run through real `cargo metadata` as the third-party oracle and the verdicts must agree.
- Unchanged stamp skips Cargo (1 call, then `unchanged`, then an edit re-checks); transient failure passes after one 10 s settle; failed check leaves no stamp; non-Cargo command skipped; cancellation rejects.

## Not done / notes
- "Closure includes Cargo work" is decided by command (`run`, `run-many`, `affected`) plus a root `Cargo.toml`, since the task closure is only known after the graph read; the manifest stamp makes the unchanged case near free.
- No live timing on the real repo was taken (no `bun` on PATH of this shell); the real-cargo fixtures ran in 0.3 s.
- The run-command wiring has no dedicated test; it is a 4-line call to the tested module.
