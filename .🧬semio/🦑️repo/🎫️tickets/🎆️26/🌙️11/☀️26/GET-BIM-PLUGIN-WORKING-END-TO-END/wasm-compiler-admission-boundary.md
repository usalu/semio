# Wasm Compiler Admission Boundary

The retained renderer caller in `🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts:56` passes no `postLink` to `buildWasmWebV1`. That option is optional at the low-level boundary. The non-threaded wasm-pack branch at `🕸️wasm-build/🟦️.ts:233–237` therefore calls the plain process path, bypassing `withArtifactCompilerAdmissionV1`. The wrapper was never injected by this caller; no evidence here shows it was stripped from an admitted child. The acquired compiler-capacity lease and Cargo jobserver regulate CPU slots, not individual compiler memory.

The ordinary repository Wasm producer constructs the admission configuration in `🏃️process/🕸️wasm/🔣️policy/🟦️.ts:127–130`: scheduler from `prepareRepositoryCargoSchedulerV1`, history in the compiler store, shim directory in the compiler build directory, selected wasm-bindgen, optional wasm-opt and wasm-tools resolved from the policy search path. `withArtifactCompilerAdmissionV1` installs `RUSTC_WRAPPER` or chains the unit cache and issues the broker/pass environment; its broker uses parent allowance and growth control.

For a durable fix, share this configuration owner with the retained adapter, derive it from its actual issued lane, retained source root, control, and selected policy, then pass it to the low-level build. Require the admission option at the low-level boundary and exclude it from the public higher-level caller options that produce it. Preserve the existing CPU lease and jobserver environment. Also route the threaded Cargo command at wasm-build line 227 through the admitted environment: currently only its subsequent bindgen uses admission even when the option exists.

Regression should use neutral fixtures and a controlled child execution port to verify both threaded and non-threaded Cargo launches receive the scheduler wrapper and broker while their existing jobserver survives; a missing admission config must be refused. Existing broker tests exercise memory accounting. A real controlled scheduler/child integration should establish per-unit admission and release, and optional post-link shims on the supported platforms. No live browser process was changed or restarted during this investigation.

## Implemented live change

The schema-backed admission option is mandatory, the shared repository owner prepares the scheduler, and both Cargo execution paths call the admitted child using the existing jobserver environment. Focused run `20261210T002400471Z-24263-bvbs2m` passed 5 tests with 29 assertions; it verifies the child environment using controlled admission and the real environment composer, validates the JSON contract with Ajv, and compares branch fixtures with SQLite. The real end-to-end scheduler/worker memory grant and TypeScript semantic compilation remain unverified. The active browser source cut was not modified or restarted.

- `21e5b519bb7ab28ee78102b74ac3f0d5b6dc7dd36069af60044e220669d1e00f` `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts`
- `8d53c241245c5a627a9ed46e15af406f4ce1765a8b98986e37791d9d990422a5` `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts`
- `73f6ebd723e0d2b243e1a1a1acc72ec79712adc90cfd923b3c01a0decaa04fdb` `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts`
- `57791f19a4e123fee0c1071aed0444e65e884fa7b81442e32d3efd9d5a6fb2a3` `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧬️schema/admission.json`
- `e6622bc94aaa7f18cd748f19d9bcd3ee30f89513dbd8477034349d8d02f3c120` `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/admission.test.ts`
- `217cac607c378ce7e5999824b7049eab06284eafad0d20ee4aadd8169dfbee53` `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/admission.json`

## Replica reconciliation

The fleet briefly replaced policy hash `8d53c241245c5a627a9ed46e15af406f4ce1765a8b98986e37791d9d990422a5` with `33e09e098c9c3ca2c12a43ac3c6c9261e8dc3f3dbf99c00bfa94141750963eda`, exactly matching the retained baseline; it likewise restored the retained adapter to baseline `15379de5322e` while policy was restored. Exact patch `wasm-memory-admission.patch` SHA-256 `0ca6395b4666a5ef4f1fd4e80f89b08a4142bc9888818f5279e0e34a7d16a159` preserves the six-file changes against cut `62431105116a`. After restoring both without replacing unrelated content, live run `20261210T002550382Z-26993-0ysm1p` passed 5/5, 29 assertions; all six fingerprints matched the patch inputs immediately afterward. Replica writer origin is unknown. A future cut must recheck all fingerprints.
