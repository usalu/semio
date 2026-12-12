# Cargo Preparation Provider Initialization

Registered Stdio run `20261210T154259438Z-60373-0c6ii2` reached Cargo admission but failed before compiling: `schema-entity-catalog` called a synchronous Cargo observation callback, which tried to require an asynchronous designated provider module.

The owned script entrypoint now asynchronously initializes the designated Cargo workspace provider when `SEMIO_CARGO_PREPARATION_ACTIVE` is set, before command contribution or dispatch. The existing provider registry validates and caches it; synchronous observation callbacks keep their existing contract. Ordinary script dispatch does not import or initialize the provider. A cancellation/deadline check follows initialization.

A top-level-await provider fixture reproduced the original failure in `20261210T155027254Z-64945-9bxjb1`. After the change, `20261210T155105861Z-65450-45hgg0` passed that fixture and a route using the real designated Cargo provider to observe the real entity catalog without generated writes. `20261210T155120456Z-65664-c11xa5` passed six provider registry tests (81 assertions), and `20261210T155133622Z-65843-975njl` passed the ordinary-dispatch lazy-loading check. These focused tests are not a completed Stdio producer or Rust compilation; the normal registered route must still be run under the existing broker policy.


## Generated-source cold route, 18:36

Run `20261210T172816996Z-42509-txhcwj` failed while the separate native generated-source runner invoked the actual entity catalog producer. Its runner authors the provider designation and workspace root but does not itself create a Cargo preparation observation or recursion marker; it also inherits its parent environment. The Cargo recipe planner separately supplies the active marker and observation path. The facade formerly used the presence of a provider map to invoke a sync callback, although the real provider immediately returns without an observation path. A designated asynchronous provider therefore failed at `require()` before its no-op could occur.

The facade now enters synchronous observation only when `SEMIO_CARGO_PREPARATION_OBSERVATION` is nonempty, matching the actual provider capture condition. Present observation with absent or malformed provider authority still fails closed; preparation dispatch with a valid active provider is still initialized asynchronously. No recursion marker was invented for generated-source ownership.

The real catalog read regression failed before the change in `20261210T183501432Z-87135-utuv5j` and passed afterward; final durable tests passed three cases in `20261210T183646513Z-88202-7pkxpl`. A separate cold-process test `20261210T183621090Z-87780-q827ta` dispatched the actual `GenerateScript` through `runScriptMain` with the real provider designation, neither preparation environment variable, and no provider preload. It checked the two generated files were already equal to their plans before the run and equal afterward; the command completed. That one-off check was removed from the permanent suite because it would require generated files to be current before unrelated tests. This is not a captured-loader or registered Stdio rerun and does not prove a Rust compilation.

Final live SHA-256: Cargo workspace facade `8af49fab3c8d0c925bdca408b2dfe3e0d6778287019b37ed53d2215d69f06469`; routing tests `7037c06698b623d3005a026e60cf1cd3bc877a9e8e377cfb832d55c1c7b9a3a3`.
