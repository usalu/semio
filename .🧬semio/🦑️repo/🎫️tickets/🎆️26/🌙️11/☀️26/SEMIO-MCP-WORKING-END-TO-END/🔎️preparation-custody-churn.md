# Preparation Custody Churn

## Root cause
- A crate preparation recipe (`[package.metadata.semio.preparation]`) is a Bun program. `preparationPlan` (`🗂️workspaces/🦀️cargo/🟦️.ts`) captures the static import closure of that program (`capture-program`, hashes of every imported module and JSON, including `🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`) BEFORE it runs the recipe, runs the recipe (40+ min for the component model), then re-hashes the closure (`assertCargoPreparationObservationCurrentV1`).
- Guarantee: the receipt built from a recipe may only name inputs the recipe actually ran against. A source edited during the run could have been loaded before or after the edit, so the run is not provably consistent with the captured hashes and must never be published.
- Failure: the edit raised a `ConcurrentEditErrorV1` ("Preparation custody changed: <path>", rank build-1) at the end of the 40 min run. Nothing on the way retried only that recipe. The error escaped `prepareCargoOwnersControlledV1`, so the whole preparation (and with it the component build) failed, and any rerun at a wider layer repeated every recipe.
- The file set is not too wide in kind: it is exactly the static import closure of the recipe script (the recipe imports the native build, so its admission schema is part of its program). Narrowing it would let a changed program publish an unproved output. It is wide in blast radius, so the cure is cheap, bounded recovery, not a smaller set.

## Fix
`🗂️workspaces/🦀️cargo/🟦️.ts`:
- New plan operation `settle`: one attempt of capture program -> run recipe -> check custody (3 checks) as a sub-plan, driven by `controlled` inside `retryOnConcurrentEditV1("build", ..., {converge:true})`. A concurrent edit reruns only that recipe against the new inputs (the observation file is deleted first, so a stale file can never be read back), waits until the edited file is quiet, uses the schema backoff, stops when the same unmoved path keeps failing (`stuck`) or the 2 h / 120 attempt convergence bound is spent, and prints `[cargo-preparation] <retry text>` naming the changed path in EN and DE. Exhaustion carries rank build, so wider layers do not multiply attempts.
- The final all-recipes check is a `settle` per recipe: attempt 1 only rechecks; a failing recheck reruns that recipe (later recipes whose inputs moved fail their own recheck and rerun the same way).
- The synchronous `drain` runs a `settle` once (no observation there).
- Output is only published when the final check passed on the inputs it captured.

## Test
`🧪️tests/🎛️preparation/🟦️.ts`, new isolated test "Cargo custody reruns only the recipe whose program source a peer edited after its capture and never publishes the stale run": a recipe imports `helper.ts`; a progress observer edits it once, right after the first run. Asserts: the recipe ran exactly twice, the published observation holds the hash of the edited bytes, and a line names the changed helper path. Before the fix this scenario ended in `Preparation custody changed: <helper>` (written before the fix; the pre-fix tree was not re-run because git restores are forbidden in the live worktree).

Pitfall found on the way: a test that replaces `process.stderr.write` without honoring the write callback deadlocks the owned child output pipe (60 s hang); spy on `console.error` instead.

## Results (`repo test-file`)
- `🗂️workspaces/🦀️cargo/🧪️tests/🎛️preparation/🟦️.ts` and `🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts`: both passed (40.7 s).
- `🧪️tests/📥️original-control/🟦️.ts` (7 of 14 fail: dependency update/fetch cancellation fixtures, no recipe involved) and `🧪️tests/🟦️.ts` (1 of 20: `maxPublicationParses` 5 > 4 in membership publication) fail in code my change does not reach (no `settle`, no recipes); not verified on a pristine tree.

## Not done
- A recipe whose own child fails inside `completeCargoPreparationObservationV1` (edit while it ran) still reports a plain child failure; only the native-orchestration script emits the source edit diagnostic. Emitting it from `completeCargoPreparationObservationV1` and restoring it in the recipe driver would make that path retry too.
