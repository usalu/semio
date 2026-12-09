# Door nesting: one `repo run repo-mcp:install` became four levels deep

Observed on g1-m03, 2026-12-08 20:32-20:52.

## Root cause 1: nesting (restart supervision never crossed the trampoline)

Process chain of one start: `script.ts` (trampoline, `startImplementationV1`) spawns the sealed loader (`--semio-role=door`, the worker). The worker rewrites `process.argv` to `[bun, script.ts, ...argv]` (`🏛️sealed/🚪️entry/🟦️.ts`, `runDoorV1`).

When the implementation or a stamp moves while the command runs, `runWithStaleReexecV1` (`🧷️format-stamps/🔄️reexec/🟨️.mjs`) decides how to restart:

- Supervised worker: it writes a request into a channel file and exits 75. Its parent runs the next worker. Supervision is only accepted when the pid in `SEMIO_STALE_REEXEC_SUPERVISOR` equals `process.ppid` (`supervisionOfV1`).
- Unsupervised worker: it becomes the supervisor itself and spawns `argv.slice(1)` as a child. After the `process.argv` rewrite that is `script.ts` again.

The trampoline never opted in, so every worker was unsupervised. The first restart spawned `script.ts` (S2) as a child of the worker L1, and S2 spawned a new loader L2. L2's parent is S2, not L1, so the token check failed. L2 was unsupervised too and nested again: S1, L1, S2, L2, S3, L3, S4, L4. That is the observed four levels of bun pairs, with a different loader digest at each level because each level re-promoted. The bounded restart counter did not help, because it only counts restarts inside one chain of supervision.

## Root cause 2: not single-flighted against the supervisor's install

`scheduledKeyV1` keys a machine-wide target (`repo-mcp:install`) by the whole normalized command line. The supervisor ran `run repo-mcp:install --parallel=8`, and `--parallel` is not a presentation flag. The Rust reinstall ran `run repo-mcp:install`. Two different keys, two machine-wide leases, two installs at once.

## Root cause 3: survival after the parent's death

Nothing in the sealed door watched its parent. A SIGKILLed trampoline cannot forward signals, so the door and its nested chain were reparented to launchd and ran to completion.

## Fix

1. `🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs` (new, light, Node built-ins and schemas only) holds the supervision primitives moved out of the reexec module (`supervisionOfV1`, `takeReplacementRequestV1`, `requestReplacementV1`, `replacementEnvironmentV1`). It adds `superviseWorkersV1`, the one restart loop.
2. `startImplementationV1` (`🏛️sealed/🚦️trampoline/🟦️.ts`) is now that loop. It runs one start (`startOnceV1`) per worker with itself as the parent and the supervision in the environment. A restart request is answered in the same process: the next start re-reads the pointer, may promote, and spawns the next worker. A door hands off at most once, never to a door for the same invocation, and no parent waits as an extra level. The chain stays trampoline plus one worker.
3. `scheduledKeyV1` keys a machine-wide target by operation and target (`run repo-mcp:install`) only. The Python oracle follows.
4. `🏛️sealed/🪦️orphan/🟦️.ts` (policy in its schema, texts in English and German): the sealed door polls its parent (parent changed, or pid gone) and stops with SIGTERM, then a hard exit after the grace window. An orphaned install therefore ends and never competes with the single-flight run.

## Tests

- `🧷️format-stamps/🔄️reexec/🤝️supervision/🧪️tests/🟦️.ts`: the loop in process; real processes behind a trampoline (flat chain, 4 workers, one trampoline); control without supervision reproduces the incident (4 trampolines, 4 distinct worker parents).
- `🗓️scheduler/🧪️tests/🛫️single-flight`: fixture request `p-install-parallel-tuned` joins the install group (language-agnostic vector), checked against the Python oracle.
- `🏛️sealed/🪦️orphan/🧪️tests`: JSON truth table, watch behaviour, and a real SIGKILLed trampoline whose door must end.

## Results

`repo test-file` on the four files (orphan 3 pass, single-flight 18 pass, reexec resilience 8 pass, sealed trampoline 15 pass) and the new supervision test (4 pass). Not run: whole-repo typecheck.
