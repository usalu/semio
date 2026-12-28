# CAD browser materialization and release custody, December 28

## Verified preflight

- The prepared instance is `.cache/b/p/m/browser/prototype/instances/d28-release/cad`. It has the shard worker and Preview2 vendor tree. No CAD materialization, extensions, activation, or work output was present. The mounted managed products volume had 1.11 GiB available and the local host volume had 19.52 GiB available when measured (run `20261228T042534863Z-17467-nzlm1l`).
- The ticket runner copies each complete transpiled tree from `work/<id>/transpiled` to `modules/<directory>`. Activation adds a copy for each extension under `extensions`. Factory transpilation may also write a stripped copy of the input component. Measure current stage capacity and expected outputs before admission. An already authorized new private instance on the roomier host filesystem can use `boot-live.ts support` to initialize its worker and vendor inputs.
- The Bun-launched Node is `/Users/ueli/.local/bin/node` v24.22.3. It accepted `--experimental-wasm-jspi` and exposed `WebAssembly.Suspending` and `WebAssembly.promising` (run `20261228T042609103Z-19052-u9uz4k`).
- The ticket uses the repository's native transpiler. Its default prototype binary was absent. The installed release binary at `.cache/b/p/m/browser/release/tools/native-transpile/darwin/semio-native-transpile` runs and advertises the required async instantiation option, with the expected managed native-transpile artifact marker (run `20261228T043003952Z-29026-xfmvd1`). Pass it explicitly with `SEMIO_NATIVE_TRANSPILE_BIN`. This preflight did not invoke transpilation.
- Materializer loading initially failed on a missing `describeHostHolderCommandV1` export (run `20261228T042625018Z-19536-m8qdt9`). A concurrent update restored it under `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:1321`, file SHA-256 `f6f3f18c3fa8faec75b6226203052bab2be57fa1c0ea01355982c6dd98940b03` at verification. The existing language-neutral command-holder cases passed against their independent Python oracle (1 test, 24 expectations, run `20261228T042918166Z-26608-2ebigh`). The live browser materialization barrel then imported and provided `transpilePluginComponentModulesAsync` (run `20261228T042932695Z-27515-5nu2fn`). No product file was edited in this audit.

## Intake boundary

Take each input from a successful managed release Cargo run for the exact component package and `wasm32-wasip2`, while the linked artifact is still in custody. Preserve its run/source provenance, package identity, absolute artifact path, byte length, and SHA-256. The Wasm component header is `00 61 73 6d 0d 00 01 00`. Failed captures inspected at preflight did not carry an eligible receipt. Complete the intake independently for `cad`, `cad-extension-spatial-shape`, `cad-extension-aec-building`, `cad-extension-aec-building-energy`, and `cad-extension-aec-building-structure`.

`production/boot-live.ts materialize` accepts this explicit path, derives the generated factory basename from the component package, builds the JSPI factory, and probes the real factory's `describe()` under Node. It validates the pinpoint descriptor ID and writes the descriptor and bridge into the installed module. `activate` records the resulting extension copies. `production/pack-candidate.ts` renders its catalogue from the installed descriptors and checks required extension IDs and channel before creating its private site. Its arguments are the instance directory and a new site path.

The official browser producer at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` checks the linked source seals and component receipt, takes the native transpiler profile from the deliverable, applies the configured release optimization, and records the browser receipt with exact core and descriptor digests. The ticket path uses the unoptimized async factory helper, writes an owner marker for each local module, and records a core digest and the published site files. Treat its output as a private Pages candidate built from captured release Cargo inputs. Use the managed browser producer when an authoritative browser-materialization receipt is required.

## Private invocation after successful intake

From the repository root, set `instance` to the prepared instance above or an initialized private instance on the roomy host volume, `wasm` to the recorded absolute component path, `id` to its exact descriptor ID, and `grant_mb` to a host-admissible budget measured for materialization. Run each component serially. The command overwrites that component's work/module paths inside the selected instance.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END'
export BOOT_LIVE_ROOT="$PWD"
export BOOT_INSTANCE="$instance"
export SEMIO_NATIVE_TRANSPILE_BIN="$PWD/.cache/b/p/m/browser/release/tools/native-transpile/darwin/semio-native-transpile"
repo capacity run --memory="$grant_mb" --cpu=1 -- \
  repo tools exec bun -- "$ticket/production/boot-live.ts" materialize "$id" "$wasm"
```

Omit `--commit-descriptor` for private materialization. After all five successful intakes, run `boot-live.ts activate` with the same environment, then pass the instance and a new private candidate path to `pack-candidate.ts` under the normal capacity grant. Recheck all installed file and descriptor pins before any browser qualification.
