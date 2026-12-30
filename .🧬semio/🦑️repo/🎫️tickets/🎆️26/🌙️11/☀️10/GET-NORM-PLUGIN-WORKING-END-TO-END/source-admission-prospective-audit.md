# Prospective source admission audit

The held-cut Norms model run stopped at unit 799 of 2089, `semio-s-artifact-norm-din4108-checks`: the source closure reached 264,883 bytes against the 262,144-byte admission bound. The reported next source was `🌡️part-6-u-value-checks/🦀️.rs`, 19,728 bytes with 16,989 remaining. This is a definite offender in the failed cut. Its live repair is owned separately.

The compiler planning unit graph is captured in memory by the managed component pass; the run log stops at the failure and does not enumerate units 800–2089. The available prior provenance directory contained no graph. An attempted light Cargo unit-graph query was denied because it lacked the Original compiler capability; the managed Cargo attempt was stopped during external registry preflight before compilation. Neither was used to bypass authority.

`repo limits --all --json`, admitted at 512 MB, read 93,477 sources and 5,753 crates and returned a paginated report, but measures source lines, recorded peak memory, and other structural checks rather than the native admission source-closure byte bound. It therefore cannot establish a definite source-byte offender or membership in the remaining managed plan. Its first page and live-tree results must not be interpreted as the requested exact-plan audit.

The retained cut was `/Users/ueli/.l/3f08/c/5169968ef1e3`. The failed run is recorded under `🗑️generated/norms-production/refresh-owned-root-fresh-capacity-retry.log`. A complete prospective answer requires preserving or emitting the authenticated Cargo unit graph and applying the existing native source-admission traversal to each selected remaining unit, including its feature/target configuration and generated source inventory. No evidence found here proves another particular unit violates that bound.

## Conservative Cargo-tree candidate scan

Authenticated `repo cargo --store=shared --configuration=prototype -- tree --offline --locked --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 -e normal,build` for the five Norms packages succeeded; 3,149 distinct local package roots occur. The following are **possible only**, not definite admission violations or confirmed remaining units. A bounded Python probe follows literal `#[path] mod` attributes from each current live package lib root, unions all cfg branches and counts physical file bytes. It ignores default modules and generated inputs, and includes tests, inactive features and target branches; this is neither an upper nor lower bound on actual admission. Some prior units have already passed; their exact feature/unit identity cannot be distinguished from this package tree. DIN16798, known to have passed, illustrates the false-positive risk. Rows with missing files are additionally incomplete. Do not repair solely based on these totals.

| union bytes | files | missing | package | manifest directory |
|---:|---:|---:|---|---|
| 576982 | 31 | 0 | semio-s-artifact-norm-en1993-checks-core | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧬️core/📦️packages/🦀️rust |
| 437332 | 26 | 0 | semio-s-artifact-norm-en1992-checks | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust |
| 429410 | 23 | 0 | semio-framework-replication-retained | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust |
| 417611 | 15 | 0 | semio-s-artifact-norm-en1994-inferences | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust |
| 362164 | 31 | 0 | semio-s-artifact-norm-din18599-checks | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust |
| 357968 | 14 | 0 | semio-s-artifact-norm-en1997-checks-geotechnics | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧱️geotechnics/📦️packages/🦀️rust |
| 346220 | 34 | 0 | semio-framework-value-retained-clone | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust |
| 344390 | 38 | 0 | semio-s-artifact-stdio-xlsx-base-calculation | /Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/📦️packages/🦀️rust |
| 343462 | 17 | 0 | semio-s-artifact-norm-en1995-kernel | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚖️kernel/📦️packages/🦀️rust |
| 337532 | 58 | 7 | semio-s-artifact-norm-iso16757-editor | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust |
| 321081 | 6 | 0 | semio-s-artifact-norm-en1998 | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/📦️packages/🦀️rust |
| 319470 | 22 | 0 | semio-s-artifact-norm-en1993-checks | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust |
| 311665 | 7 | 0 | semio-framework-value-native-receiver-protocol | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust |
| 310529 | 13 | 0 | semio-s-artifact-norm-en1994-checks | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust |
| 309908 | 31 | 0 | semio-plugin-decl-media | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📦️packages/🦀️rust |
| 305664 | 20 | 0 | semio-s-plugin-norm-app-surface-live-editor | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🎛️live-editor/📦️packages/🦀️rust |
| 300434 | 16 | 0 | semio-plugin-runtime-ops | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📦️packages/🦀️rust |
| 299959 | 15 | 0 | semio-s-spatial-kernel-semio-session | /Users/ueli/Documents/semio/✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust |
| 298289 | 28 | 0 | semio-s-artifact-norm-din16798-checks | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📦️packages/🦀️rust |
| 297866 | 32 | 9 | semio-s-artifact-stdio-xlsx-base-mutations | /Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/📦️packages/🦀️rust |
| 294610 | 16 | 0 | semio-s-artifact-norm-en1995-scene | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust |
| 291907 | 12 | 0 | semio-s-artifact-norm-en1995-schema-timber | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚖️timber/📦️packages/🦀️rust |
| 290072 | 16 | 0 | semio-framework-value-factory | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust |
| 289740 | 32 | 0 | semio-plugin-reactor-turn | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📦️packages/🦀️rust |
| 285576 | 22 | 0 | semio-s-plugin-norm-app-surface-panels-inspection | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🧾️panels/🔎️inspection/📦️packages/🦀️rust |
| 285025 | 27 | 0 | semio-s-artifact-norm-en1996-scene | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust |
| 284184 | 8 | 0 | semio-s-artifact-norm-en1993-checks-special | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🔗️special/📦️packages/🦀️rust |
| 283407 | 18 | 0 | semio-s-artifact-norm-en1999-scene | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust |
| 282390 | 23 | 0 | semio-os-store-codec-registry | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📦️packages/🦀️rust |
| 282379 | 14 | 0 | semio-s-artifact-norm-din4108-inferences | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust |
| 281553 | 27 | 30 | semio-s-artifact-stdio-xlsx-base | /Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust |
| 279460 | 6 | 0 | semio-s-artifact-norm-en1992 | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/📦️packages/🦀️rust |
| 279091 | 11 | 0 | semio-s-artifact-norm-en1998-inferences | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust |
| 278910 | 14 | 0 | semio-framework-pack-record-retained | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📦️packages/🦀️rust |
| 276626 | 22 | 0 | semio-framework-value-native-encoding | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust |
| 276259 | 34 | 7 | semio-s-artifact-norm-din4108-editor | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust |
| 275477 | 17 | 0 | semio-framework-replication-history | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/📦️packages/🦀️rust |
| 272905 | 14 | 0 | semio-s-artifact-norm-en1999 | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/📦️packages/🦀️rust |
| 269175 | 31 | 0 | semio-framework-3d-mesh-document | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/📦️packages/🦀️rust |
| 266369 | 17 | 0 | semio-plugin-document-media | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📦️packages/🦀️rust |
| 265190 | 18 | 0 | semio-framework-value-snapshot-projection | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/📽️projection/📦️packages/🦀️rust |
| 265030 | 22 | 0 | semio-framework-replication-mutation-messages | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/🎮️mutation/📨️messages/📦️packages/🦀️rust |
| 263009 | 16 | 0 | semio-plugin-window-config | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📦️packages/🦀️rust |
| 262880 | 31 | 7 | semio-s-artifact-norm-vdi3805-editor | /Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust |
| 262345 | 20 | 0 | semio-framework-value-control-contract | /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust |
| 262226 | 19 | 0 | semio-plugin-reactor-jobs | /Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/📦️packages/🦀️rust |

## Actual parser: no-feature WASI production probe

The repository `readRustSourceClosureV1` parser was run on 46 local Cargo-tree candidate library roots with `wasm32`, `wasi`, `p2`, 32-bit, no test and no features. The following counts are actual for that exact probe configuration, not a proof of the remaining graph unit ordering or feature activation. `generated: () => undefined` means generated sources cannot be evaluated; an error is not a pass.

| crate | source bytes | files | declared features |
|---|---:|---:|---|
| semio-s-artifact-norm-en1993-checks-core | 551317 | 28 | none |
| semio-s-artifact-norm-en1992-checks | 384403 | 23 | none |
| semio-s-artifact-norm-en1994-inferences | 301287 | 12 | test-support |
| semio-s-artifact-norm-en1997-checks-geotechnics | 357968 | 14 | none |
| semio-s-artifact-norm-en1995-kernel | 336816 | 15 | none |
| semio-s-artifact-norm-iso16757-editor | 270684 | 40 | none |
| semio-s-artifact-stdio-xlsx-base-mutations | 290415 | 31 | testkit |
| semio-s-artifact-norm-en1995-schema-timber | 291907 | 12 | none |
| semio-s-artifact-norm-en1993-checks-special | 284184 | 8 | none |
| semio-s-artifact-norm-en1998-inferences | 277434 | 8 | test-support |

XLSX calculation could not be measured: its generated source requires compiler materialization. The EN1994 inference compliance subtree is 301 KB in total, uses shared `super::*` helper definitions and cannot be fixed merely by moving its entire subtree into another crate.

## Full local library sweep and generated inputs

The expanded audit streamed the 20,660-line resolved Cargo tree, deduplicated and checked every local library manifest using the actual repository source parser. An independent Python path extraction confirmed 1,905 unique local manifests in this tree; the earlier 3,149 figure did not represent distinct local paths. All 1,905 emitted a probe row in `20261227T020916626Z-59660-6004zw`. This remains a no-feature WASI library sweep, without host build scripts, proc-macro target cfg or compiler provenance. At the observed point in the ongoing source repairs it reported three authored violations: XLSX mutations at 290,415 bytes and 4,172 lines, EN 1997 catalogue at 4,029 lines, and the still oversize interim EN 1995 kernel at 4,165 lines. It also deferred the XLSX calculation module.

The follow-up supplied the parser's deferred-input observer for the calculation package's actual build-script declaration. It measured 499,471 authored bytes, 64 authored files and 9,512 active lines before the separately deferred `worksheet_functions.rs` and `worksheet_units.rs` are counted. The ordinary generated-source admission cannot clear those authored limits. Its generated inputs still need the real compiler attestation after a source ownership split.

The calculation sources now use a shared worksheet value and evaluation interface. Workbook recursion, budget accounting and dispatch remain in the calculation owner. Text/date/criteria, numeric/statistics, financial and engineering worksheet families borrow that evaluator. The current source probe measured calculation at 217,980 bytes, 17 authored files and 3,699 lines, with the function-registry input deferred. The family sources measured 95,909 bytes for text, 97,454 for numeric, 61,004 for financial and 28,044 for engineering. Engineering now has a distinct build owner for the existing unit table generator and its authored units JSON. These are source-boundary results, with Rust compilers and full retained publication still to verify.

A fresh authenticated, locked Hub Cargo tree after the ownership edits fed a second sweep. The run `20261227T022322802Z-20923-651f4x` emitted 1,932 local library results with no default authored file, byte or active-line violation and no probe error. It recorded one deferred generated source each for worksheet calculation and engineering. This sweep uses the declared no-feature target-library configuration and ordinary default bounds. The exact build still checks selected features, host units, package-specific limits and compiled generated input custody.

## Implemented source-owner splits

EN1994 inference now delegates shared compliance helpers, inputs and column checks to a shared owner and fire/bridge checks to a second owner. WASI source probe: inference 143,368 bytes / 7 files, shared 87,447 / 5, fire 71,086 / 1. Its local lock and offline locked Cargo tree resolve. Rust compilation remains pending.

EN1995 kernel delegates authored catalogue data and connection/bridge numeric primitives to separate owners; timber delegates input bounds and gaps to a validation owner. Latest WASI probe: kernel 248,067 bytes / 3,976 active lines; timber 250,627 / 3,955. A host `repo limits` scan still found the kernel at approximately 4,085/4,000 active lines; that remaining host issue is assigned separately. Local lock was regenerated offline; no compile was run.

XLSX mutation moves reversible dynamic-array metadata, outside-array comparison and shared XML-diff helpers to an array-metadata owner. WASI probe: mutation 260,271 bytes / 3,756 active lines; metadata 31,739 / 433. The split preserves a single copy of each algorithm and requires compiler/type validation and shared lock refresh.

The XLSX worksheet evaluator numerical, financial and engineering domains now each use a statically dispatched wrapper over the shared WorksheetEvaluation port. Their authored WASI closures are respectively 97,454 bytes / 1,822 lines, 61,004 / 1,161, and 28,044 / 597. Engineering has a build script for the deferred worksheet unit table using the existing factored generator; generated bytes and Rust compilation remain pending. Static method-name and exported-visibility checks passed, but are not type checking.

Counting the generated function registry against the previous 217,980-byte, 3,699-line calculation unit independently predicted 269,017 bytes and 4,188 lines. The registry source and generator now belong to `semio-s-artifact-stdio-xlsx-worksheet-functions`. A neutral ownership and generated-budget fixture passed two tests and 18 assertions with Ajv and SQLite. Calculation and mutations then passed the actual locked, offline native `check` in `20261227T023123643Z-51635-hfw1wo`. The final locked Hub tree used the five plugin component entry crates. The renewed WASI authored-source pass `20261227T023216200Z-55659-sp6ys5` processed 1,933 local library roots, with zero default declared-bound violations and zero reading errors. The function registry and engineering unit table remain deferred for exact compiler source custody in their respective owners.

## Sealed EN1994 visibility review

For retained cut `/Users/ueli/.l/3f08/c/3fca954095c4`, every cross-owner `inputs`, `columns`, `model_limits` and fire call inspected resolves to a public symbol. New owner manifests list their direct external Rust crate dependencies, and both retained Hub and EN1994 locks contain the expected local dependency edges. Five moved production leaf files match earlier cut `5169968ef1e3` exactly after the intended visibility promotion and fire import change; the moved shared helper block likewise matches after visibility normalization. No concrete source-level visibility or forwarding fault was found. This is not a Rust type check.
