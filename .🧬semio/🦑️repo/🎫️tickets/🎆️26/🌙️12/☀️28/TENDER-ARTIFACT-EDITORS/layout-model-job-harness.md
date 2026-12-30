# Actual typed Layout / Job harness preparation

`layout-model-job.rs` uses the real `semio_plugin::natural_json::NaturalJsonOwner<LayoutSnapshot, LayoutGraphValidation>`, actual Layout model and actual Job fixture. `layout-model-job/Cargo.toml` names those product crates, Job `testkit`, the actual value and pack JSON crates, and serde_json. The 71,795-byte exported Layout fixture is the existing `🗑️generated/layout-en.json`. The cases attempt valid typed receive and story comparison, truncated JSON refusal, duplicate-story graph refusal, and cancellation before output, followed by controlled owner and output retirement. The fixture Vec is constructed outside the Job; this is not a PDF attachment-custody proof. Rejections are currently asserted as general failures, not yet as an independently attributed graph/grammar error. The test is an authored proposal and may require fixes after its first real typecheck or runtime run.

All path dependencies and the fixture resolve on this workspace; the test parses with the pinned Rust formatter. No substitute model or duplicate plugin trait is included. `🗑️generated/layout-model-job/Cargo.toml` is the generated workspace manifest with adjusted relative paths to the same actual crates and the authored test. No `Cargo.lock` exists there and no full offline metadata resolution or actual compilation has succeeded. There are no matching Layout model or plugin rlibs in the ticket build target, and its old Hub `debug/deps` is absent.

Two repository-tooling lock attempts were cancelled while still waiting for machine admission, before Cargo launched: `repo cargo --store=shared --configuration=prototype -- generate-lockfile --offline --manifest-path …` requested a 512 MB tool query with a 1,712 MB shortfall; `repo tools exec --light cargo -- generate-lockfile --offline --manifest-path …` unexpectedly requested a 2,112 MB cargo grant with a 3,021 MB shortfall. No enforcement bypass or cold typecheck was attempted. The metadata and lock graph are therefore **unverified**, including any missing cached registry packages or workspace lock conflicts.

From the repository root, when capacity is available, the exact generated-manifest preflight is:

```sh
repo tools exec --light cargo -- generate-lockfile --offline --manifest-path '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/layout-model-job/Cargo.toml'
repo tools exec --light cargo -- metadata --offline --locked --format-version 1 --manifest-path '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/layout-model-job/Cargo.toml'
```

Save any metadata output under the ticket generated folder. Only after lock/metadata succeeds and an appropriately admitted compiler lane is available, run the focused test through repository Cargo ingress:

```sh
repo cargo --store=shared --configuration=prototype -- test -j1 --offline --locked --manifest-path '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated/layout-model-job/Cargo.toml' --test layout-model-job
```
