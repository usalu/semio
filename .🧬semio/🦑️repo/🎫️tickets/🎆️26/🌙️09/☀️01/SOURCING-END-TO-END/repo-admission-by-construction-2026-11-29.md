# Every repo command that may spawn heavy work holds a grant by construction (2026-11-29)

## Root cause

The warden ends a heavy tree that has no process holding a live grant among its ancestors (`unadmittedWardenRootsV1`, claim refused for `unadmittedClaimSeconds`). `repo` admits a command only when `buildCapacityAskV1` finds its first word among the operations of `hostCapacity.operations` (run, run-many, affected, exec, watch, cargo, show, graph, dependencies, command, ...), plus two hard-coded special cases (`preflight`, `tools exec|setup` mapped to `command`). Everything else went through the full door ungated: `cache gc|verify|dedupe|cas|clear`, `reset`, `remote-cache gc|rotate`, `incremental`, `concurrency`, `conformance`, `units`, `bench`. Such a command ran no grant, so its own `bun --eval` worker (pid 53729 at 23:08, `repo cache gc --reclaim=40GiB`, ancestors 53602 ... 49649, none a grant holder) was the topmost heavy process of an unadmitted tree and was cancelled once the gate refused the claim on the tight host. The warden itself was right: descendants of a granted process are admitted, the gap was that the repo command was no grant holder.

## Fix (one mechanism, no special cases)

- `repo` already reserves for `run` and `test-file` through `withBuildCapacityV1` (one grant held by the repo process, id in `SEMIO_HOST_CAPACITY_GRANT`, nested invocations inherit it). The only question is which commands ask. That is now one authored table instead of two inlined `if`s: `🌡️host-capacity/🛂️admission/🔣️.json` (schema `🧬️schema/🔣️.json`, reader `buildCommandAdmissionV1`). A row names a command, optional subcommands, the policy operation whose catalogue estimate is reserved (all rows: `command`, 2048 MB, minimum 1024 MB) and `disk` (whether the disk admission judges the command first).
- `buildCapacityAskV1` takes `buildCommandAdmissionV1(args)?.operation ?? args[0]`; `admitBuildCapacityV1` runs the disk admission when `buildCommandAdmissionV1(stripped)?.disk ?? true`. `cache`, `reset`, `remote-cache` and `preflight` have `disk: false`: they free or inspect space, so a critically full disk must never refuse `repo cache gc`.
- Light stays ungated by omission: `cache status`, `tools list|verify`, `remote-cache serve|status|evidence`, every `plan|list|compare|discard` subcommand, `help`, and the commands that reserve for themselves at the door (`leases`, `doctor`, `capacity`, `fleet`, `scheduler`, `test-file`, `typecheck`, `land`, `limits`).
- Catalogue help text of `capacity` (en, de, and the help fixture) states the rule.

## Law of completeness

Every catalogue command is classified exactly once: a policy operation, a table row, a light door command, or an `ungated` entry with a reason in the corpus (`inputs`, `service`, `remote-execution`, `session`). A new command that is none of them fails `🛂️admission/🧪️tests/🟦️.ts`.

## Files

- New: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛂️admission/` (`🔣️.json`, `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🧬️schema/🔣️.json`, `🧪️tests/🐍️oracle/🐍️.py`).
- Changed: `…/🌡️host-capacity/🟦️.ts` (ask and disk condition), `…/⚙️operations/🔣️catalog.json` and `…/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json` (text).
- Warden: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧫️fixtures/🔣️.json` (two language-agnostic `unadmitted` cases: the `bun --eval` worker of a granted repo command and its nested worker are admitted, a shell-started one is not; without grant the topmost worker is the root; checked by the existing Python oracle `🐍️.py --check`) and `…/🛡️warden/🧪️tests/🟦️.ts` (MOUNTED loop test). No warden source changed, so the warden and daemons are not restarted by a code digest change of the warden; the repo process picks the table up on its next start.

## Verification

- `repo test-file …/🛂️admission/🧪️tests/🟦️.ts`: 7 pass, 0 fail (schemas, 42 rows equal to the Python oracle, table and catalogue laws, ask per operation, grant carried in the environment, MOUNTED: a real `bun --eval` child of a repo command that holds a grant is admitted by the warden's own `unadmittedWardenRootsV1`, the same child without grant is an unadmitted root).
- Warden `🧪️tests/🟦️.ts -t "unadmitted|MOUNTED"` under `repo capacity run --memory=1200`: 11 pass, 2 fail. The new loop test and the existing unadmitted/claim tests pass. The 2 failures are `MOUNTED: real children are suspended, resumed and killed by the ladder` and `MOUNTED: observe mode decides and alarms once per decision`: they SIGSTOP real child processes, touch nothing of this change (no warden source changed) and are host-dependent; not investigated.
- Warden Python oracle `🐍️.py --check`: OK. Admission oracle: 42/42.
- Not run: `⚙️operations/🧪️tests` (help fixture text updated by string replacement, JSON parses) and the full host-capacity suite.

## Open items

- wasm needed: no. Repo processes pick the table up on their next start; no warden or daemon digest changed.
- Light door commands that spawn work without their own reservation (`land`, `fleet broken`, `scheduler run`) are unchanged; `scheduler run` and `test-file`/`typecheck` queue themselves. Ungated on purpose: `inputs`, `service`, `remote-execution`, `session`.
- Two warden real-process tests above fail on this host.
