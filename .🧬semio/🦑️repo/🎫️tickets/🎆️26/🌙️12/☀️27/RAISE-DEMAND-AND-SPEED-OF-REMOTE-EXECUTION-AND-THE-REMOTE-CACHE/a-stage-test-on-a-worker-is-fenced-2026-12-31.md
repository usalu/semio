# 🚧️ A checkout test on a worker is fenced, 31 December 2026

Stage `a-stage-test-on-a-worker-is-fenced-stage`, sum `d729c6b53e1597dca58869c3d64b04719b28f06f5431f022a587956f8d3872e2` (9 files). `stage-reach.py`: `clean` (contract, Rust, native, worktree 0); 2 landing steps (first the `🚧️fence` module and its schema, then the three files that import it). After `a-worker-without-its-sandbox-takes-no-units-stage` and `lent-work-runs-behind-the-machines-own-stage`.

**Not run:** no test, no type check, no worker. Done: syntax check of each `.ts`, import paths resolved, JSON and Python parsed, and `sandbox-exec` trials of a hand-written profile of the same shape in a scratch folder.

## Files

`RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `CT` = `RE/🚀️offload/🔬️checkout-test`.

| File | Change |
|---|---|
| `CT/🚧️fence/🟦️.ts`, `🧬️schema/🔣️.json` | new: fence table, profile, environment filter, refusal, judging, answer entry, wrapper `fencedCheckoutTestsV1` |
| `CT/👷️worker/🟦️.ts` | the production worker is wrapped; `finish` may return `auxiliary` |
| `CT/🔌️client/🟦️.ts` | the `done` outcome carries `fence` |
| `RE/👷️worker/🟦️.ts` | two edits: the auxiliary entries of `finish` go into the action result. Base: the lent stage's text `b958fac8…` (with its `sandboxLoss` lines) |
| tests | `CT/🚧️fence/🧪️tests/🚧️profile/` (`🔣️.json`, `🟦️.ts`, `🐍️.py`), `RE/👷️worker/🧪️tests/🚧️fenced-answer/🟦️.ts` |

## What is fenced

- **Fenced:** a request with `file` and no `overlay` (test file), or `overlay.gate.kind` `tests` or `typecheck`.
- **Not fenced, unchanged:** `kind: "operation"` (`cargo carried` among them), the overlay gate `cargo`, retained Rust tests, compile units.

## Rules and reasons

| Rule | Reason |
|---|---|
| no writes but: the copy (`~/.l/w-…`), a temporary folder of the run (`/private/tmp/semio-fence-…`, `TMPDIR`), the verdict folder, `/dev` | the run's own places |
| `<state>/scratch` | private capacity folders and scratch of tests |
| `<state>/vitest-selection` (tests) | the runner's selection cache |
| `<state>/b/p/m` (type check) | incremental build information. **Inferred**, not verified |
| live `.🧬semio/🦑️repo/⚡️cache/implementation/leases` | leases of the stored tools. Not redirected into the copy: a real folder there would make the copy the owner of the store (`sealedStoreOwnerV1`) and its snapshots foreign |
| `~/Library/Caches/semio/host-capacity` | the run books memory in the machine's one table |
| `~/Library/Caches/semio/runtimes` | runtime caches. Bun's transpiler cache is off |
| live text of each changed file: unreadable, the reader is killed | a swallowed refusal must not pass |
| `.ssh`, keychains, `/private/etc/ssh` and `semio`, cloud, git, npm and Claude credential files; `f/identity` but `pins-*.json` and `registration.json` | secrets |
| `launchctl`, `security` may not start; `/bin/ps` runs outside the sandbox | 28 December; `ps` is set-uid and the capacity gate needs it |
| environment: listed names and `SEMIO_`, `NX_`, `LC_`; never a name with token, key, secret, credential, password | the job service's environment stays out |

**The rest of the live tree stays readable.** Denying it would break: `✏️s`, `.🧬semio`, `.nx` and `.cache` (links of the copy into live), stored tools, packages under `node_modules`, and every plain test file (it runs in the checkout itself). Cost: a test that reads an unchanged file by a live path passes; the bases are compared at send time only.

## Refusals, answer

- macOS only. Linux is refused: the bubblewrap wrapper binds one writable tree and cannot close single files. Windows is refused.
- Probes: a small profile before the copy is built, the real profile after. Failure: `refuse`, `not-ready`, with the reason in en and de. The cool-down of `not-ready` covers the kind `test` only, so compile units go on. The worker still advertises the checkout-test property.
- `fenced: true` is **not** a field of the `Result` JSON: its schema is closed, so an older requester would reject the answer. It is one auxiliary metadata entry `type.semio.dev/checkout-test-fence` (`FenceEntry`: `fenced`, `violations[{rule, paths, ended?}]`, `unjudged?`), which older requesters ignore. No entry: never official (`checkoutTestOfficialV1`).
- A failed run: refused paths are read from its output; `[fence] …` lines in en and de go to stderr.
- A test needing its own sandbox: typed `unmet` answer (`condition own-sandbox`), exit 0. Every requester asks another machine or runs the file itself.

## Red on the base

`RE/👷️worker/🧪️tests/🚧️fenced-answer/🟦️.ts`: `expect(metadata.auxiliary_metadata.filter(…)).toEqual(['{"version":1,"fenced":true,"violations":[]}'])`. On the base the worker drops the entry, so the list is empty. It imports only modules of the base. The profile test cannot load on the base.

## Tests to run

```
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🚧️fence/🧪️tests/🚧️profile/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🚧️fenced-answer/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🪜️behind-its-own/🟦️.ts
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts
```

A type check of the four `.ts` program files is owed too. The real `sandbox-exec` case is skipped, and says so, inside another sandbox (the hub's light line): run it in the slot or on a Mac by hand.

## Against the light line, still open

- No proof that every loaded file came from the copy (`leaves-the-copy.py`), no `copy-still-live.py`, no `OFFICIAL` line; the keeper must also compare bases and count passed cases.
- Network, signals to other processes and local daemons (mesh, graph) are not closed; a daemon outside the sandbox can write for a test. Priority comes from the lent stage; no memory kill at the need.
- A daemon started by a fenced test inherits the fence and may outlive the run.

## Doubts

- **The writable list is read from code, not measured.** `repo test-file` and above all the type check may write more (graph state, compiler stores). Expect violations in the first trial; they name the path, then add a row with its reason.
- Rust test files that build will be refused their stores.
- A killed program gives no path: the entry lists all changed files, `ended: true`. A memory kill looks the same and then costs only the official verdict.
- Refusals are parsed from output lines. A relative path is resolved against the copy's root, so one printed from a subfolder may be named wrongly or dropped. A run that times out gets no entry.
- `ps` outside the sandbox can show the environment of other processes of the same account.

## Overlaps with unlanded stages (same files; by stage.json against live, not merged)

- `CT/👷️worker`: `hub-keeps-last-step-stage`, `hub-keeps-its-tools-current-stage`.
- `CT/🔌️client`: `stopped-runs-teach-their-peak`, `no-cut-yet-asks-again`, `lent-cargo-books-what-it-needs`, `a-compile-error-is-an-answer`, `typecheck-native`.
- `RE/👷️worker`: the lent stage (base), and `sandbox-step-3-worker-stage`, a split of the sandbox stage whose worker text (`335fa891…`) differs from the one the lent stage builds on (`494629c7…`) by the two `sandboxLoss` lines. Whichever lands, look at this file again.

## Try it by hand on a worker, once live

1. From the hub, with the class open for that one machine: `repo stage test <a small clean stage> --language en -- <one test file>`. In `repo fleet status` the machine must take the job.
2. In the answer: no `[fence]` line, verdict as on the hub.
3. Red pair: a stage with a test that writes `<checkout>/x`, reads the live text of a changed file and calls `launchctl version`. Expect three `[fence]` lines and no file `x` on the worker.
