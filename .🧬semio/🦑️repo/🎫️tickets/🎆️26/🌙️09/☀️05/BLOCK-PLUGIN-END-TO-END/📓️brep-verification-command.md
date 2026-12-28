# BRep verification after the release

From the repository root, the managed native test command for the optional hub and solid fixture is:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '✏️s/🔌️plugins/🧱️block/Cargo.toml' -p semio-s-plugin-block-hubs --features brep --lib
```

The focused filter `planar_solid` may be appended after `--lib` to run the solid cases; first run the full hub library suite when capacity permits. The independent language-neutral solid fixture oracle can be run separately from the same directory:

```sh
repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️brep-solid-oracle.mjs'
```

The Block root is the hubs package's declared Cargo workspace. Its live `Cargo.lock` contains the hub package and every current direct normal, optional and dev dependency name, with no extra names in that entry. This is a static edge check, not a Cargo resolution or freshness receipt; a stale transitive lock or missing registry input may still make the managed test refuse. The commands above were not executed here.

The canonical `make_box` implementation is exported as `semio_framework_3d_brep_construction::primitives::make_box` by the separate `semio-framework-3d-brep-construction` package, not the current direct hub dependencies. Add it as a scoped hub **dev-dependency** for a real box round-trip regression and refresh the affected workspace locks through the supported repository Cargo owner; its package is absent from the current Block lock. Existing transitive availability is not a Rust direct-dependency contract. The exact test also needs the constructor's recorder types through direct imports or an already direct reexport, confirmed while implementing.

At the bounded read of the active `3476f9040dd5` descriptor log, no Cargo JSON error diagnostic was found in the complete 1.86 MB log. A UI memory growth warning was followed by more completed compiler artifacts; a later durable-group growth request succeeded and the descriptor compiler reported still running at 760 seconds. This is not a terminal failure. `repo cargo --parallelism=1` is the documented managed Cargo selector for a separate Cargo command; `repo components describe --help` exposes no direct parallelism or memory-grant selector. Do not infer that the Cargo flag can be inserted into `components describe`, and do not retry an ongoing job. A genuine terminal admission refusal should be diagnosed with its exact receipt and supported capacity/fleet controls before choosing a recovery.

Read-only receipts `20261227T091233501Z-68376-7wbfqz`, `20261227T091258706Z-69433-sd6uog`, `20261227T091326510Z-70292-99g4fa`, `20261227T091333770Z-70565-ax3k1j`, and `20261227T091348031Z-71085-3ewnz2`. No build or test was started.
