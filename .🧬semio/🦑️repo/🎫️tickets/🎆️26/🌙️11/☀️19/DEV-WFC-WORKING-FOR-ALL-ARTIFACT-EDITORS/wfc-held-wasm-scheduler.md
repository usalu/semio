# Held Wasm scheduler authority

The held React renderer passed its guest source root to prepareRepositoryWasmAdmissionV1 as the scheduler tool root, selecting a scheduler whose protocol differed from the in-process admitted broker. Admission now checks the actual issued cut against its exact source and current control, and selects the workspace scheduler only when the issued repository and code roots both equal the workspace; otherwise it retains the source scheduler. The scheduler's existing proof and protocol guard remain unchanged. The renderer still compiles and resolves Cargo inputs against the retained cut.

Generic buildRepositoryWasmWebV1 passes no held capability and retains its previous scheduler selection. The prepared WGPU path uses its own BuildScript and direct buildCargoArtifacts with cut-owned Cargo inputs, not prepareRepositoryWasmAdmissionV1; this mismatch was not established there.

Repo light 20261216T233528718Z-14088-90873h passed 2 focused tests and 16 assertions, including SQLite selection oracle, forged/wrong-source refusals and renderer source forwarding. Earlier 20261216T233349508Z-13632-8k5fqj was red before the law was implemented. The wrapper reported an unrelated captured-loader promotion error and used a sealed generation for the wrapper; the tests read the live source. No native build ran.
