# Mounted Interaction Fault Stage Runner

The managed Cargo owner is semio-plugin-tests-09-2, declared by 🧷️companions/🪛️tests-09-2/📦️packages/🦀️rust/Cargo.toml. Its lib mounts plugin_builder_contract_tests_5 from the part-5 root, which includes the original selection-modes test. The requested test is expected to be plugin_builder_contract_tests_5::topology_failure_preserves_pruned_selection_for_retry; this exact filter has not yet been confirmed by executing the test binary. The package declares artifact-app-testing; the command uses the feature, --lib, --frozen, --exact and --nocapture.

interaction-fault-stages.ts validates the two original regression source hashes, generated regression patch hash, foundation/part-5 facade hashes, package manifest hash and revalidation candidate hash. It uses public repo land checkout without landing anything. To avoid the 256-character path limit including the checkout's .<pid>.tmp suffix, it stages the shorter foundation facade and redirects its include to a new a.rs in the ignored generated overlay, containing exactly the patched original fixture. It refuses relocation if that fixture contains a relative include/path/file macro. It appends the exact injected test body to the included part-5 root. Maximum checked absolute stage path with a conservative 10-digit temporary suffix is 253 UTF-16 units. The baseline r has only the fixture and test; candidate g also stages the revalidation source. Neither stage touches live files.

Preflight passed in run 20261213T171143238Z-27198-9gws3n; stage preparation alone passed in run 20261213T171221745Z-27654-989b1c. No compilation or test was launched. The candidate interaction source SHA-256 is 75853a5822ae8a5c5baf6db8f1182a106ca4e83b9823a8b64f3fecd95ad7e9aa. Baseline/candidate stages are in 🗑️generated/r and 🗑️generated/g. Capture files are distinct. These stage trees include generated test source and must be removed with generated outputs at ticket close.

The exact commands emitted by the generator are:

```sh
repo stage cargo './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/r' --store=shared --configuration=prototype --parallelism=1 --capture='./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/interaction-fault-r-capture.json' -- test --frozen --manifest-path '🧰️framework/Cargo.toml' -p semio-plugin-tests-09-2 --lib --features artifact-app-testing plugin_builder_contract_tests_5::topology_failure_preserves_pruned_selection_for_retry -- --exact --nocapture
repo stage cargo './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/g' --store=shared --configuration=prototype --parallelism=1 --capture='./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/interaction-fault-g-capture.json' -- test --frozen --manifest-path '🧰️framework/Cargo.toml' -p semio-plugin-tests-09-2 --lib --features artifact-app-testing plugin_builder_contract_tests_5::topology_failure_preserves_pruned_selection_for_retry -- --exact --nocapture
```

Require baseline to compile and run exactly one test, then fail specifically at the expected preserved-pruned-selection assertion; compiler error, zero tests or other failure is not red proof. Require candidate to run that same one test and pass, then verify both captured receipts and stage input hashes. The fixture injection and async macro have not been compiled; they may need correction before either verdict. repo stage cargo supports --capture and --parallelism through its actual parser despite omitting them in help, and uses the managed overlay ingress. No headed browser or native compilation was run here.

## Managed execution

The red stage was submitted in managed run `20261213T171333721Z-28484-u8whtk` under a 4,608 MB outer capacity request, one job, and native offload disabled. The run is initially queued while the existing Wand candidate and browser test retain their grants. The green stage stays prepared pending the actual mounted red result.

## Native stage admission

The outer 4,608 MB wrapper never admitted or started the overlay after nearly an hour. Its exact queued process was checked and cancelled in `20261213T181047233Z-98059-yetrwa`. The same red test and captured inputs were resubmitted directly through the repository stage Cargo command in `20261213T181053760Z-98148-ovuy2o`, which retains the repository's managed Cargo admission and per-unit growth. No test verdict has been obtained from either run.

The direct stage created its overlay and reached managed Cargo. Cargo rejected the framework umbrella manifest with `cannot specify features for packages outside of workspace`, captured zero units and exited 101. This invocation did not execute the regression. The package-owned manifest must be used for the next exact-filter run.

The companion belongs to the repository root Cargo workspace. The root manifest explicitly includes `semio-plugin-tests-09-2` and the companion declares the requested feature. The same test, stage inputs and filter were submitted to that manifest in `20261213T181655692Z-2941-v7bedy`, with a distinct native capture.

## Warm Lane Compiler Refusal

The root-workspace staged red command `20261213T181655692Z-2941-v7bedy` entered Cargo and compiled 423 units. It then exited before test execution: Rust E0786 found an invalid metadata version in the warm p5ea9b lane's wit_bindgen_rust_macro dylib while compiling wit-bindgen 0.57.1. The capture has exit 101 and no successful receipt. A local read after the run found the named dylib absent (`20261213T190039709Z-68009-qtniyg`), so the bad artifact could not be inspected. This is a compiler/cache refusal, not the expected test failure. The supported next attempt uses `repo stage cargo <generated>/r --store=isolated --configuration=prototype` and the same exact root-workspace filter, with unique capture paths. Do not clear the shared store or alter the active release lane. Reuse typed result assertions only once the intended red test executes.
