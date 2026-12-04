# Current Stdio CAD descriptor admission

The committed JSON declares three hosted kinds owned by `stdio`: `s.stdio.step`, `s.stdio.dwg`, and `s.stdio.dxf`. Its ten distinct dialects are STEP AP214 wildcard and CC1–CC6, DWG AC1018 and AC1024 wildcard, and DXF R12 wildcard; there are twenty app rows. The assembly's three registered-surfaces laws compare registered app rows and hosted-kind rows to that JSON, check one editor and one viewer for each dialect, and compare activation kinds to app kinds. These are native assembly/descriptor laws, not a proof of the current Wasm or a current live Hub session.

The generated native `descriptor_is_fresh` test has a concrete missing-file gap: `stdio-cad` is absent from `DESCRIPTOR_MIGRATED_PLUGINS`, so `std::fs::read` errors on its expected packed descriptor are accepted by that test. The existing deferred watcher separately demands an emitted descriptor pair and its agreement with the frozen source witness, and is not changed here. A missing descriptor cannot honestly establish freshness merely from that generated test passing.

Normal model publication emits the descriptor from the linked actual component, retains that emission, and binds its semantic digest, actual component digest and source evidence in its receipt. Its retained reader checks the pair, component header, length, digest, receipt and source digest under its artifact task. Hub bootstrap preflight requires each selected committed pack to exist and validates declaration claims; later receipt checks bind component and descriptor bytes. These checks do not independently establish that an old committed descriptor matches today's source before a current native or Wasm emission exists. No narrowly proven production admission bypass was identified in these paths, so no production gate or native test contract was altered during the active deferred run.

Evidence inspected: `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🦀️.rs`, `🧩️component/🔣️.json`, `🧪️tests/🗂️registered-surfaces/🦀️.rs`; framework `🔌️plugin/🧪️tests/🧬️generated-test-contracts/🦀️.rs`, `🔌️plugin/📦️model/🟦️.ts`, `🔌️plugin/📦️model/👓️reading/🟦️.ts`; Hub `🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts`. The mapping above was independently enumerated from the actual committed JSON with Python. No compiler, browser or watcher was started.

## Missing-pair law repair

The generated plugin freshness macro now registers `stdio-cad` in its macro-local migrated roster, so any failure to read its committed packed descriptor causes that native gate to fail. Its Stdio CAD branch also reads the companion committed JSON and fails on a read error. The committed files exist (385,681-byte pack and 1,766,431-byte JSON). The roster is local to this generated native test; it does not change model publication, Hub admission, or other plugin registrations. The initial presence-only gate has since been strengthened as described below.

`stdio-cad-descriptor-presence.json` provides language-neutral positive and missing-file vectors; `stdio-cad-descriptor-presence.test.ts` validates that contract independently with Ajv and inspects the actual generated macro and committed files. Before the edit it failed on the missing roster entry; afterward `repo tools exec --light bun -- test <absolute test path>` passed one test with ten assertions. This is a focused static/contract check, not execution of the native Rust gate. No compiler or watcher was started.

## Assembled JSON freshness

For `stdio-cad`, the native macro now passes the committed JSON and the same freshly assembled packed descriptor to `descriptor_json_freshness_fault`. The helper decodes the descriptor into the existing typed `PackageDescriptor` and uses the same `CanonicalDescriptorValue::catalog_json` serializer as native emission, then compares the canonical bytes. A missing, unreadable, malformed, stale, or differently formatted JSON file refuses; no temporary directory or alternate serializer is introduced. Other plugin behavior is unchanged.

The shared Rust freshness fixture law now covers the actual emitted fixture pair, valid stale JSON, malformed JSON, and invalid assembled pack. It is not executed here: the component build remains deferred. `stdio-cad-json-freshness.json` contains neutral positive, stale and malformed cases; `stdio-cad-json-freshness.test.ts` validates them with Ajv and native JavaScript JSON parsing and checks that the actual macro connects to the helper and canonical serializer. It failed before implementation and then passed one test with six assertions. The earlier presence contract also passed one test with ten assertions. Those lightweight checks do not replace the native Rust law or a current emitted component witness.

## Historical native byte convention and fixture scope

The retained native emitter pair at `🗑️generated/stdio-describe/stdio-cad/` is byte-for-byte identical to the current committed pair. Both JSON copies are 1,766,431 bytes and SHA-256 `582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571`; both end with a newline. Both Pack copies are 385,681 bytes and SHA-256 `eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b`. This verifies the actual historical emitter's byte convention against today's committed files, but does not establish that the current assembled source still emits that pair.

The `#[cfg(test)] freshness_tests` module is mounted in `semio-plugin-extension`: its crate root `🧩️extension/🦀️.rs` mounts `🛂️describe/🦀️.rs`, which mounts that fixture module. `semio-plugin` reexports the same describe module. The deferred watcher selects the component package's exact `descriptor_is_fresh` test, so the component's generated gate will call the new helper but dependency-crate unit tests, including the fixture law, are not run by that command. No new native build was started.


## Active frozen input comparison

The active `repo cargo` child for `semio-hub-stdio-cad-component --lib descriptor_is_fresh -- --exact` reads `/Users/ueli/.l/3f08/s/repo-3`. At this sample all nine files in the Stdio CAD extension directory, including its registration tests and committed JSON/Pack, were byte-identical between that snapshot and the live tree. The generated-test-contracts macro, canonical describe helper, and separate freshness fixture module also matched byte-for-byte. The JSON SHA-256 remains `582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571`; the Pack SHA-256 remains `eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b`. This selective comparison does not establish equality of the complete transitive source closure or prove that a newly assembled descriptor matches the committed pair.

The running exact component test calls the freshness gate but does not execute the dependency crate’s separate positive/stale/malformed fixture module. The watcher will run the registered-surfaces integration tests only after the component gate succeeds. A future focused native invocation of the owning dependency crate fixture is needed to exercise that separate law; an actual fresh emission and the registration test receipt remain necessary for current-source proof. No build or code was changed by this comparison.


## Active descriptor receipt binding

Native Cargo PID 77750 uses snapshot `/Users/ueli/.l/3f08/s/repo-3`; its descriptor log records prefix `554886133336`, matching the consistent full snapshot receipt `sha256:5548861333369bfba1bae6c096f2243192b99140fbcda9580a3f45118889f45f` for this checkout. The source lock identifies live Repo Cargo wrapper PID 43471. A read-only call to the existing watcher’s witness function selected the same full digest and descriptor JSON/Pack hashes `582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571` and `eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b`. The three registration test names expected by the watcher match the current registration source. No current receipt mismatch was demonstrated.

The native descriptor test has not yet passed. Its later registration suite takes a separate source snapshot, which must be evaluated using its own witness; it is not automatically the descriptor snapshot. No build or watcher was started or changed by this audit.

## Native descriptor verdict at 14:18:21 UTC

The repository-owned native command exited zero after the exact descriptor_is_fresh test passed, 1/1. Its retained proof binds the full snapshot sha256:5548861333369bfba1bae6c096f2243192b99140fbcda9580a3f45118889f45f and the emitted pair. Independent hashes of the emitted JSON and Pack equal the current committed pair, respectively 582be29f0e0b3c25d9f3650314ace7691751f967672c0f329c0ac06b0df38571 and eabfc92007c89e80679428e772ea3282b7137ea5f8ae08e612854a10b3c98a2b. Repo reported 596 changed live inputs out of 177,383, first Cargo.lock, so the build verdict is scoped to the named snapshot. The registration owner has started capturing a separate source snapshot for its registered_surfaces test and has no terminal result yet.

## Independent registration admission

Registration captured the separate held snapshot `79f73f34537c…` and retained one live Cargo orchestration grant. Its owner reported an expected 14.1 GiB of writes and a 2.8 GiB floor at 14.9 GiB available. The compiler-image admission wait reached 153 seconds without executing a named registration test. Repo already invoked its owned reclaim path for approximately 2.2 GiB and had a separate active collector. No additional collector or build was started.
