# Focused CAD Test-File Candidate

A small genuine CAD Rust integration root is `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs`. The current dry run routes it to the `cad_model_diff` target in `semio-s-artifact-cad-cad-model-diff`, avoiding the aggregate CAD editor fixture. It tests actual CAD diff application, composition and refusal. Run from the repository root:

```sh
repo test-file --lang=en -- '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs'
```

A read-only `--dry-run` verified the route to `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad-model-diff --test cad_model_diff`. The shared unit cache can reuse matching provisioned compiler units, but no matching prelinked executable was established; the manual `/Users/ueli/t/cad-test[-b]` Cargo caches are not proof of a hit in the canonical shared Repo lane. The earlier real editor commands-authority run 12 obtained 386 local unit hits but still timed out after 1,153,211 ms while compiling 122 additional units.

There is no public timeout flag in `repo test-file --help`. Native routing sets the declared 900,000 ms budget from `🔬️test-file/🔣️.json`; the runner uses `stretchedBudgetV1` and arms its deadline. The internal inherited contention variable `SEMIO_TEST_BUDGET_STRETCH_BASIS_POINTS` accepts 10000–80000; for example, 20000 stretches the nominal 900 seconds to 1800 seconds, the shared suite/Bun schema ceiling. This variable is an internal inherited contention mechanism, not a documented user-facing timeout option, and the ceiling prevents an unrestricted cold-build budget. No heavy job was started for this inspection.

An acceptance-width sample found a single eligible fleet worker. The exact candidate was submitted once as a remote-only check, recorded in `🗑️generated/testfile-cad-model-diff-fleet-current.log`. It captured immutable snapshot `2b978a48f263` and entered worker selection. A subsequent worker-selection or test verdict is required.

The attempt returned `no-idle-machine` in 26.1 seconds and executed zero test seconds. The declared test was pinned to `g1-m14`; the worker listed as idle was outside that eligibility restriction, and the compatible worker had 1792 MiB versus the 2304 MiB request. The current native fallback was submitted once through the same public `repo test-file` route with its existing local-only offload setting. Its receipt is `🗑️generated/testfile-cad-model-diff-native-current.log`.
