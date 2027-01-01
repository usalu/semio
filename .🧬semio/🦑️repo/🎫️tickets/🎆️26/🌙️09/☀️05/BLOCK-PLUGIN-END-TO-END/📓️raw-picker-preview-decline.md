# Raw picker preview decline

An exact, still-current Complete replay with `preview:false` now declines only the active pending preview and leaves the original import in progress. The picker pays the transition from its authenticated Source and sets a one-way flag within the existing shared preview owner. The guest observes that flag without waiting for a previously published page; old `preview:true` replays cannot re-enable it. Foreign transport, stale document revision and insufficient credit cannot make the change. Any partial or complete page remains in its shared owner and follows the existing paid retirement path when format and picker close.

The BRep original-Source fixture adds a case that waits for a real preview page, exercises foreign/stale/unfunded declines, performs the valid decline, checks old replay cannot revive it, verifies preview worker progress, and closes both owners. Independent Ajv checked the neutral scenario in run `20270101T115118120Z-171-qzvt2w`. Rust test and mounted performance behavior have not been compiled or run during the active native/release build.


## Fixture route and no-credit accounting

`repo test-file --dry-run` selects the native library target of `semio-s-artifact-block-3d-editor` in its Block 3D workspace (`20270101T115443158Z-4492-e0q7v2`); its `brep_import::tests::picked_brep_preserves_exact_source_and_rejects_stale_or_cancelled_delivery` test admits an `OriginalJobFixtureCaller`, retains its dispatch and admits the decoder before driving the real picker, BRep receiver and terminal owner closes. This is a package-level fixture, not mounted browser evidence. The dry run reported an in-flight promotion using a previously promoted snapshot; it did not compile. Capacity sample at review had −1266 MiB headroom, eight running grants and a danger warden, so no parallel native build was started.

Review found a liveness/accounting edge in the initial decline: a turn could pay its route receipt and then discover insufficient credit for the shared decline bit. Repeating the same grant could spend on every retry without progress. The route and optional bit now use one all-or-none two-item, two-work quote before either mutation. The fixture retries twice under a one-item original grant and asserts `Retry`, zero receipt and unchanged preview, then confirms the funded decline. This added Rust law is not yet run.


## Native build correction

The shared native build `20270101T104544908Z-25580-b7njsf` reached media ingress and failed because `AtomicBool` has no `RetireOwned` implementation. The shared slot now stores a private `AtomicU64` through readable 0/1 accessors, retaining the same Arc and acquire/release semantics. The framework already implements controlled `OwnedAtomicU64Retirement`; the all-or-none receipt quotes its actual size. The neutral fixture does not encode the scalar byte size. The correction is on disk; a coordinated native rerun is still needed.

The first renderer-target compile reached semio-plugin-decl-media-ingress and
stopped with E0277 on the original AtomicBool. The fix uses the framework's
already-retirable AtomicU64 behind the flag's existing custody and charges
the whole combined route and flag receipt before mutation. The selected Rust
files and Block3D fixture parsed in 20270101T120013563Z-10052-rkz2yj.
Managed retry 20270101T115937584Z-9321-e579ow selects one renderer test.
The retry was live at inspection and had not reported a test result. The
Block3D fixture itself still needs its own execution.

