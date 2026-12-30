# The sidecar launcher loads nothing that others edit before its fallback

Why `build-agent` and `compile-health` failed on 22 Dec: the live tree had the code that reads `FleetQueueProtocol` before its schema. The launcher imported that code itself, so it died at load, before its own fallback to the newest sealed snapshot could run.

## `minimal-launcher.patch` (TypeScript and data only, not applied)

- `🛰️sidecar/🟦️.ts` is now only the launcher: four `node:` modules and `🚀️launch/🔣️.json` (schema beside it, refusal texts in English and German). It reads the seals in `.cache/f/k`, newest first, checks the sha256 of the sealed runtime module, loads it and hands it the live entry. Only with no usable snapshot it imports the live runtime, inside a guard. With `SEMIO_SIDECAR_CHILD` it imports the runtime beside it, inside a guard.
- Everything else moved to `🛰️sidecar/🎛️runtime/🟦️.ts`. The process entry keeps its path, so topology, running launchers and handover stay as they are.
- Each role list of the sealed role closures and of the probe names `🎛️runtime`.
- There was no pointer file of the sealed snapshot: the seals are the pointer. No writer, no Rust change.
- `🧪️tests/🪂️launcher-closure`: static list of 2 files, hard maximum 2; dynamic imports only inside `try`; 7 selection cases with a Python oracle; a broken stand-in for each of the five most edited modules, with the sidecar starting from the sealed snapshot. 16/0.

It applies with no reject on the chain copy and on today's tree. `launcher-closure.superseded.patch` is replaced by it: do not apply. It does not touch a file of `held-state.patch` or of 95.

After applying:

- Snapshots sealed before the patch hold no runtime module. The launcher passes them over and starts the live code, and the role fallback refuses them too, until the daemon has sealed once with the new code.
- A change of the supervisor itself takes effect when it is sealed, not when it is saved.
- `incoming-merge` also edits the launcher: its hunk for `🛰️sidecar/🟦️.ts` no longer applies. Apply `incoming-brake.after-minimal-launcher.patch` instead, after `✋️holds` has arrived (not tested: `✋️holds` is not here).

## Other entries that start by themselves

Modules of the repo loaded before a fallback can act (static imports, TypeScript parser, chain copy):

| Entry | Modules | |
|---|---|---|
| replica daemon (`boot.sh`, `boot.mjs`) | 0 | `boot.mjs` is one bundled file that imports only `node:` statically: it has the head start |
| warden (`🛡️warden/⌨️main`) | 114 | no fallback behind them; the running one starts from a staged copy, not the live tree |
| `compile-health` | this launcher | covered |
| `fleet-power` sidecar | 261 | no fallback |
| `fleet-host` sidecar | 258 | no fallback |
| `fleet-mesh` healer | 26 | no fallback |

I took "health probe" to be `compile-health`, the health sidecar; I found no other entry of that name.

## `held-state.patch`: held is not a failure

Both supervisors (TypeScript and Rust) say `held` with `heldBy` (`record` or `held`) while a child is not started because of the retirement; `sinceMs` is when it was held, and `lastExit` is printed as the earlier exit. It applies on the chain copy, on today's tree, and after 95 and the follow-up of 90. Sidecar tests 33/0 (base 32/0), operator 5/0, no new type error. The Rust half is **written only**: not compiled, its tests not run.
