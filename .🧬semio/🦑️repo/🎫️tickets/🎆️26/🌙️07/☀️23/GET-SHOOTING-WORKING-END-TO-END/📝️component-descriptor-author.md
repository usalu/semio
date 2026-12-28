# Per-owner release descriptor authoring

A generated `component-describe-release` task now belongs to each authored plugin or extension cdylib Cargo owner. It runs only in an admitted live release Original, resolves and checks the physical manifest and exact authored component identity, then delegates to the existing `ComponentsScript describe <plugin-id> --profile release --facet browser`. That driver retains its normal runtime entries, browser support, selected Cargo owner preparations, real emitter and `describeMode:"write"` behavior. Existing `component` and `component-model` tasks retain their shipped verification paths.

The task is uncached and serial. Its fixed prerequisites are the descriptor emitter, native transpiler, browser support and wasm-opt; the existing native preparation machinery adds only the selected crate's actual Cargo generator closure. The generated snapshot-source admission defaults this writing task to live; an explicitly frozen Original is refused by the runtime wrapper. It never uses dependency exclusion.

Files changed:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧬️generated/🔣️.json`, `🟨️.mjs`, `🟨️.d.mts`, and `📸️snapshot/🎯️source/🟦️.ts`: generated target contract and live source admission.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs`: owner-specific graph task.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts` and `✍️authoring/{🔣️.json,🟦️.ts,🧪️vectors.json,🧪️.test.ts}`: manifest-bound live authority and existing driver delegation.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧪️tests/🧩️component-author/{🔣️.json,🟦️.test.ts}`: neutral generator and selected-owner graph cases, with independent TOML parsing and Ajv policy validation.
- `.../inference/🧪️tests/🧩️component-cache/{🔣️.json,🟦️.ts}`: update the full set of generated targets, including the already-existing model target, while retaining every component cache assertion.

Checks:

- Authority vectors: `20261227T030027536Z-23026-sw6cdp`, 1 test / 14 assertions; their red run was `20261227T030006759Z-22293-5i4haq`.
- Owner target, strict cache schema, exact manifest command, selected generator and unrelated exclusion, and live front-door resolution: `20261227T031004173Z-48388-pldnfe`, 1 test / 26 assertions. Initial missing-target and missing-front-door red runs: `20261227T025845521Z-19054-e1fhke` and `20261227T030947948Z-47693-2bw4u4`.
- Existing shipped component cache suite: `20261227T031057030Z-51100-k60zzb`, 1 test / 42 assertions.
- Existing source-planner test: `20261227T031027731Z-49540-5td2of`, 1 test / 16 assertions.
- Driver script import: `20261227T030130303Z-25761-uwf1ew`.

The real selected-owner author task was not executed: a separate authorized live attempt is already waiting for compiler capacity. The follow-on command, if needed, is `repo --tool=semio --workers=off run semio-hub-shooting-component:component-describe-release --configuration=release --source=live --parallel=1 --output=stream`. Successful emitted pairs, release model, local-site session and browser acceptance still require the release owner's actual execution.
