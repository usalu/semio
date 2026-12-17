# Nested Grant Inheritance Fix, 15 December 2026

Source log: `🗑️generated/opus-1214/accept-release-norms-16.txt` (release run 16, step 8 of 22, `@semio-tech/framework-os-shell-rs:typegen:release`).

## Cause

1. Inheritance is variable-based. The native `repo cargo` verb (Rust, `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`, `tool_admission`) borrows from a parent grant only when `SEMIO_HOST_CAPACITY_GRANT` is in its environment and the row is a live current-format grant (`LedgerTransaction::parent_grant_held`). A missing variable and an absent or foreign row both fall back silently to an admission of its own. That admission is a fresh cargo-sized request (2112 MB) judged against the machine, so the parent run's resident memory is part of the "held by other applications" figure of the unreachable rule (`hostPossibleMegabytesV1`).
2. The chain `native:owner-command` to `typegen` to `cargo:command` to `repo cargo` hands the variable on by hand at every hop. The owner-command hop builds the child environment from the transported caller environment only (`⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts`: `scriptInvocationEnvironment(this.invocation, env)` where `env` carries no `SEMIO_HOST_CAPACITY_*` variable of the process, only the invocation frame adds them). The other chains that inherit correctly (rustc units of `repo cargo` growing the grant: "unit ... memory grant is 3219 MB: asking the host to grow", "admitted cargo-growth") pass `process.env` and therefore keep the variable.
3. Evidence that this is structural and not a one-off: in runs 8, 13 and 14 the same typegen `repo cargo` was admitted as its own machine grant ("admitted cargo with 2112 MB enough to start", log lines 823, 47448 and 47596). It only passed because the host had room at that moment. In run 16 the host could give out 1631 MB above the floor, so the new grant could never be admitted and the unreachable rule refused it after 180 s. Meanwhile the run grant of 3219 MB sat idle beside it.
4. The TS gate already protects its own nested requests through process ancestry (`ancestorsOf`, `hostNestedLeaseV1`, `creditHostRequestV1`, `hostAncestorDeadlockV1`), which is why the wasm jobs log "runs inside the grant". The Rust verb has no ancestry fallback, and the spawn sites did not repair a lost variable.

## Fix

A grant is now found by process ancestry wherever a nested repo command is spawned, independent of which hop dropped the variable.

- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧲️inheritance/🟦️.ts` (new, re-exported by `🌡️host-capacity/🟦️.ts`):
  - `hostInheritedGrantV1` is the pure choice: the live, whole grant of the nearest ancestor process (larger grant, then smaller id, among grants of one process). Lent, nested (`nestedIn`), quiet planning and foreign rows lend nothing.
  - `hostCapacityInheritanceV1(environment, policy, ports)` answers the `SEMIO_HOST_CAPACITY*` variables to hand on (one-shot handover, phase marks and requester excluded). A named grant that still lives is kept with its plan. A missing or dead one is replaced by the ancestor grant and the stale plan dropped, so the child reads the budget from the grant row. Switched off or disabled gate: nothing. Never throws, reads the ledger without reclaiming.
- `🏗️build/🌡️host-capacity/🧲️inheritance/🟦️.ts` (new library binder, `inheritedBuildCapacityEnvironmentV1`, bound to `BUILD_HOST_CAPACITY_POLICY_V1`, re-exported by `🏗️build/🌡️host-capacity/🟦️.ts`).
- Wired into every nested spawn of the build:
  - `⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts`: the `native:owner-command` child.
  - `🏃️process/🦀️cargo/🎟️admission/🟦️.ts`: `runRepositoryCargoCommandV1` (`cargo:command`, the failing call) and `runRepositoryCargoTests`.
  - `🏃️process/🦀️cargo/🏭️inventory/🟦️.ts`: the mutation bridge capture.
- Because the child now carries the grant, the existing Rust borrow path applies: it runs inside the parent grant and grows it by the difference through the growth request, as the wasm units do. The machine budget is not charged again, and the warden, memory guard and growth request path are unchanged (a borrowed child that needs more than the grant still asks the host for the difference and can be refused or preempted).

## Not done (needs a build)

No cargo was allowed, so no Rust file was touched. Residual hardening for a follow-up, once capacity is free:

- Rust `tool_admission`: when the variable is absent or the row is absent/foreign, look for a live grant of a strict ancestor (`observe_ancestor` over the roster) before admitting as a fresh request, same rule as `hostInheritedGrantV1`.
- Rust and TS unreachable rule: a request with an ancestor grant should be judged on `least - ancestor credit` (the TS waiter record is already credited by `creditHostRequestV1`, but `hostLeastMegabytesV1`/`hostPossibleMegabytesV1` still use the uncredited request).

## Tests

`🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧲️inheritance/🧪️tests/`:

- `🧫️fixtures/🔣️.json`: 10 language-agnostic cases (nearest wins, two grants of one process, id tie-break, lent, nested, quiet, foreign, non-ancestor, empty ledger, no ancestors).
- `🐍️.py`: independent Python model of the choice; `🟦️.ts` also checks each case against an independent SQLite query (`bun:sqlite`).
- `🟦️.ts`: environment tests (missing, kept live, replaced dead, none found, one-shot variables, switched off/disabled, unreadable ledger) and an end-to-end test where a real child bun process under a real grant of its parent finds that grant in the real ledger through its real ancestry (`📜️child.ts`).

Evidence: `repo test-file -- <...>/🧲️inheritance/🧪️tests/🟦️.ts` gave 19 pass, 0 fail (run `20261215T043713564Z-27092-r6is6y`). The neighbouring `🪆️nested-lease` test still passes (32 pass).

Failures seen in neighbouring files and not caused by this change: `📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` declares `ADMISSION_BOUNDS_V1` twice (lines 16 and 127; another agent's edit in progress), which fails `📬️test-body`; the inventory test fails on its own fixture validation and a missing `grid2d` collector file.
