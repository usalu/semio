# Tender component checks

The standalone Pages application uses the TypeScript implementation. This check covers the separate Hub component built from Rust on macOS with the repository toolchain. The [build driver](build-tender-wasi.mjs) takes Cargo release selectors from the repository's profile generator and builds the locked Hub composition for wasm32-wasip2. It sets an 8 MiB stack and a 512 MiB memory maximum. The resulting component digest for this run was d6451451763d6a223d2a10a0ffc4b1c892533fe5568cfed6c1788833be6fafae.

| Build | Largest core in bytes | Declared functions |
| --- | ---: | ---: |
| Development dependencies with the composition optimized for size | 274800790 | 904323 |
| Release | 159158971 | 391243 |

An earlier fully unoptimized development link exceeded the one million function limit. The partially optimized build linked, but its core exceeds the framework's 256 MiB optimizer input bound and the JavaScript-hosted JCO transpiler trapped during generation. The release build passed both repository bounds. The two other release cores measured 1187 and 531 bytes.

The [guest check](verify-tender-wasm.mjs) uses the repository's native transpiler, module rewrites, host shim, actor input wire and descriptor reader. Build semio-native-transpile with its own locked Cargo manifest into the ticket's generated native-transpile target directory. Run the guest check with Node's TypeScript transform enabled, the release WASM file path and the flags `--release --codec --browser`. The [Chrome harness](browser-wasi.mjs) serves the generated module and browser WASI shims on a temporary loopback origin.


## Results

The native transpiler handled both linked builds. Both ran in Node 24.22.3 and Chrome 157.0.8103.79. Each guest returned the same 419155-byte descriptor Pack as the installed component. Its JSON matches the installed object exactly after parsing. The installed JSON follows the native emitter's key ordering. There are ten editor profiles across four artifact kinds and one Tendering viewer.

The schema query returned a nonzero 32-byte value. The guest rejected a plain test document name, then accepted a fixture matching the repository's server-issued ID format. It created a 306-byte document Pack and a 252-byte history file. Reading back the pair produced an 82-character mirror with the expected empty EUR bill and no rows. The check exercises the shared Tendering codec. It does not mount each editor. The build check ends before the separate Binaryen optimization and full Hub distribution process. The WebAssembly files are temporary test products and are not part of the static Pages build.

## Invitation release

The release rebuilt after the Swiss price reconciliation change. The largest core measured 159162719 bytes with 391284 functions. The other cores measured 1187 and 531 bytes. Node and Chrome 157.0.8103.79 agreed on all eleven descriptor entries. The installed 419155-byte Pack matched byte for byte and the JSON matched after parsing. Both guests returned a 32-byte schema hash, a 306-byte document, 252 bytes of history and the expected 82-character empty mirror. The 37 Hub tests ran before the final Swiss change. The standalone SIA suite passed all 32 tests after that change.

The framework's artifact-codec-table-and-replay implementation rejects direct apply-ops and envelope replay with “codec requires an original retained reduction operation”. Its time-travel retirement tests require that refusal. This check covers creation and readback only. The browser worker and native editor command tests use separate paths. End-to-end editing and replay in a mounted desktop application still need verification.

## Release with structured authoring and GAEB X85 to X87

The release build used the repository's WASI profile with a single Cargo job and 128 code generation units for the Tender component, to fit the macOS machine. The rebuilt component has SHA-256 `c62e74e81fec8ea86545a81b540569127f75779c716bc64c90d4942761858393`. Its largest core included 193,007,716 bytes of names. The release transpiler now drops these before verifying the optimizer limit and sending either local or remote input. Diagnostic builds and explicit symbol retention preserve names. The original component remains untouched and its digest is checked after transpilation. The release input has SHA-256 `65f639cea4f694e0e3923006e8542f8ddeb01e2c0da0d12011a06e784146fe22`. The main core measures 171,990,355 bytes with 414,404 functions. The other cores measure 1,187 and 531 bytes.

Eight strip tests passed using Node's test runner with Playwright assertions and the WebAssembly engine, including a [neutral named-component fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🧪️tests/named-component.json). Bun stalled during test discovery. The new case first failed against the old cache digest and subsequently checked that the cache and actual staged bytes agree, that the input remains intact and that lowering the size limit below the executable extent still rejects the component.

## Shared runtime verification

The Node Preview2 shim's optional wall clock shortcut treated byte offsets as typed-array indexes. This put the nanoseconds outside the 12-byte datetime result. The host now writes seconds and nanoseconds at byte offsets zero and eight relative to the result pointer, including after WebAssembly memory growth. All eleven host shim tests passed, including the [memory vector](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🧪️tests/wall-clock.json). Both shared test modules passed strict TypeScript checking. An additional broad type check of all transitive framework dependencies exhausted the configured 2.25 GiB compiler heap. Checking the two changed materialization entry points with the TypeScript compiler API exposed an optional environment read in the optimizer stage. Both files now report zero diagnostics. The complete Tender application has its own passing strict type check.

The [complete release run](guest-open.md) verified all editor profiles. The optional Binaryen pass was started on the earlier component and stopped when the buffered decoder change superseded that component. It was excluded from the final guest checks. The Pages release contains no Hub WASM and uses a separate build.
