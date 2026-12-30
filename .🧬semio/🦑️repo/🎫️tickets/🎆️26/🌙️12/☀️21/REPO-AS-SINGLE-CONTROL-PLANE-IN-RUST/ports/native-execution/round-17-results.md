# 🧪️ Round after turn 17: 7b, 7c, 11, 11a, producer half, 11b

23 Dec, macOS, debug, tree copy of 09:22. Command: `sh round-17.sh`.

| Part | Result |
| --- | --- |
| compile | no error in any patch |
| `repo-graph-registry` | 15 passed, 3 ignored |
| `repo-graph-generation-reader` | 30 passed, 1 ignored |
| `repo-graph-native-stage` | 8 passed |
| `repo-graph-producer` | 33 passed |
| `repo-cli` library | 295 passed, 7 ignored |
| TypeScript twins `declared-dependencies`, `declared-run` | 6 passed |
| a cached result needs no extra process | proven with `count-processes.sh`: the hit succeeds where no process can be started, an executing run fails there |
| `repo-cli` binaries and integration tests | 14 passed, 1 ignored (a first attempt was stopped by the disk guard) |
| the engine starts the real wrapper | proven with `wrapper-proof.sh` and the built `repo`: it runs the issued command and refuses one it was not issued for |

The wrapper creates `.🧬semio/🦑️repo/📊️metrics/coverage/js` in the checkout. The proof forbids writes there, so a fresh copy needs that folder before the proof; without it the first attempt failed with `EPERM`. The command in the proof is a harmless `git version`: no Cargo build ran through the engine.

Not run: Linux, Windows, a real sealed graph, a real crate target from start to end, times.

## Corrected in the patches

All in tests, none in the engine:

- 7b: the made-up registry named a `package.json` as the manifest of an owner, and the made-up tree had no Cargo script.
- 7c: the made-up registry had no `catalogProviders`; the test read `inputs` from the task definition, but a run document holds them in its graph slice; one TypeScript import went one folder too far up.
- 11a: the TypeScript twin of 7c expected absolute script paths, which 11a removes.

## Open: 7d shows a disagreement about caching a crate's `build`

Case `leafBuild` of `declared-crate.json`:

| | `cache` | decision |
| --- | --- | --- |
| TypeScript (`cachedOutputsAdmittedV1`, `target-policy/🟨️.mjs`) | `false` | `side-effecting`, `mutates-workspace` |
| native producer (`admitted_outputs`, `native-producer/targets.rs`) | `true` | `deterministic`, `pure-function-of-inputs` |

The native producer exempts every target whose `metadata.semio.execution.kind` is `native` from the rule that a cached producer must declare outputs; TypeScript does not. The target declares no outputs, so by reading the code a cache hit on a fresh checkout would report success without building. Not tried on a real target.

The two also write the dependency inputs differently (`^nativeSources` against `{closureOf, tests}`). The assembly expands the second form; whether both name the same files was not compared.

Until this is decided, 7d stays out. Its test compares only made-up crates.
