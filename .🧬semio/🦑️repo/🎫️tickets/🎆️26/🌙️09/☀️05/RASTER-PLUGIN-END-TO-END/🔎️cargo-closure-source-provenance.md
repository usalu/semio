# Cargo closure source provenance

The Raster activation receipt had 6,264 unit dep-info rows under the temporary closed workspace. An independent comparison (run `20261221T002207380Z-52943-0q2kon`) found that each projected digest matched the corresponding source-cut file; one unrelated manifest had genuinely changed in the live checkout and remains a stale source. Invocation inputs were already canonical, not the cause (`20261221T002805652Z-65884-lohoz0`).

The selected compile attempt now retains its issued closure. Its planner maps only entries from the materialized mirror chain and refuses the generated manifest, lock and mirror declaration. The provenance session requires that issued closure plus the admitted invocation, reads each original counterpart through its physical custody, compares the digest and retains the original for final recheck. Raw unit leaves and physical Cargo receipt remain unchanged. Source-tree aggregation rejects conflicting observations rather than overwriting them.

Owners: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts`, its `🧩️component-pass/🟦️.ts`, `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts`, and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts`. Neutral fixture and schema are beside `🧩️component-pass/🧪️tests/🦀️invocation-provenance.test.ts`.

The previous code failed the duplicate-digest test (`20261221T003120534Z-73121-up0cuy`). The neutral digest cases were validated by AJV and an independent SQLite comparison; nine focused Bun tests passed (`20261221T003552342Z-86335-tadtu0`). Final focused repeat passed nine tests and 39 assertions (`20261221T003655574Z-92955-8g3z7n`). Targeted `repo typecheck --no-importers` reached the compiler but failed to produce diagnostics: `invalid build.typecheck.bounded-native-compiler-output-required {}` (exit 2, `20261221T003727771Z-95100-09tdqc`); type correctness is therefore not verified. The four selected source files were unchanged relative to snapshot `467c33002399`. Full Raster activation must be rerun against a fresh source capture; the old receipt cannot be retroactively repaired.


## Typecheck refusal investigation

The native wrapper returned a parseable header with process status zero and no stderr; otherwise the caller would have raised the distinct native process failure. The decoder refuses invalid receipt schema, overflow, inconsistent body extent or timing, and non-absolute file entries. The retained run stores no private wire, so its exact receipt cannot be inspected.

The current Rust writer at `🔬️typecheck/⚙️compiler/🦀️.rs:133` bounds combined output at 16,777,088 bytes and emits `overflow: true` when exceeded. On macOS its other generated header and file-list conditions appear consistent with the decoder: it emits file entries only for a normal completed child and only for absolute existing files, using UTF-16 length. If the promoted executable matches this writer and delivery was complete, overflow is the evident reachable refusal; the retained evidence does not establish either premise or measure the output. A child crash by itself is represented by a zero-file receipt and produces a distinct error. A same-selection replay without recording the private receipt is unlikely to classify the cause. No diagnostic replay or source edits were made.


The supported smaller normal route is `repo typecheck --no-importers -- '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts'`, repeated for each owner. This has not been run, and a one-file selection may still load a large transitive TypeScript program; it is not guaranteed to avoid the output bound. The existing managed run used the same route with four explicit paths.


## Compact diagnostic path investigation

The failing run contains three separately enrolled native compiler calls. In the current local owner, preparation first requests `includeProgram` (thus `--listFiles`), then, when no listing was retained, requests a list-only discovery; errors in these preparation attempts are caught. The final compiler call is made when no prepared result survived, and its refusal is reported. The retained log does not include any call's private receipt and does not prove which requests overflowed.

The existing exported `runTypecheckV1` owner can execute a diagnostic-only run without a listing prepass: construct the touched input using `resolveTypecheckPathsV1`, options using `typecheckArgumentsV1(["--no-importers", "--all-errors", "--", selectedPath])`, and call `runTypecheckV1(root, touched, options, "en", {cacheDirectory})` with `produceInputs` absent. `typecheckCompileV1` invokes the installed TypeScript compiler without `--listFiles` or `--listFilesOnly` when `SEMIO_SOURCE_SNAPSHOT_USED` is absent and `includeProgram` is false. A real pinned `repo tools exec --light` Python probe observed both that variable and `SEMIO_NATIVE_TYPECHECK_COMPILER` absent (`20261221T004730210Z-23636-07k0kt`); under the same environment the owner uses its existing capacity-admitted fallback, not the native output protocol. This is an internal owner API, not an advertised CLI option, and it has not been run.

For meaningful evidence the caller must target a separately authenticated immutable cut containing the exact four source versions, confirm its installed TypeScript and dependency links and the freshness of needed generated declarations, place its configuration/cache within this ticket's generated directory, and use `--all-errors` to include relevant imported-file diagnostics. Omitting `produceInputs` also omits generated-owner refresh, and the light route has no snapshot used-source receipt; a live-tree run cannot establish a stable whole-program result. A normal one-file `repo typecheck` remains the supported CLI, but can include the same large transitive program and was not proven to avoid the limit. No compiler was launched during this investigation and no deterministic protocol defect was established.


The prepared input `📜️typecheck-diagnostic.mjs` invokes the exact exported owner API with those options, an isolated ticket-generated cache, all four owner paths and a fail-closed check that the light environment has neither snapshot-record nor native-compiler variable. Its syntax passed `repo tools exec --light node -- --check` (`20261221T004850909Z-33097-yejgtz`). On the specified `e2ab940d2051` cut, a no-compiler probe imported the owner and resolved exactly four check files, zero declaration pairs, `noImporters: true`, and `allErrors: true` (`20261221T004901862Z-34441-62qgmm`). That cut has the TypeScript compiler and `@types` paths (`20261221T004824499Z-29671-jlzz1n`); existence alone does not establish dependency contents or generated-input freshness.

From the repository root, after Raster releases capacity and after those prerequisites are independently verified, the exact proposed command is:

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/promoted-native/repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/📜️typecheck-diagnostic.mjs /Users/ueli/.l/o/3f08/c/e2ab940d2051 \
  🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts \
  🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts \
  🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts \
  🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts
```

The output is the owner's structured result, with process exit 0 only for `status: passed`; exit 1 denotes reported diagnostics or declaration drift and infrastructure failures are not passes. Its `maximumDiagnostics` reporting cap and generated-declaration limitations still apply. The actual compact compiler command remains unexecuted and its resource use and result are unknown.

The fallback is capacity-admitted and time-limited, but its current `typecheckCompileV1` implementation accumulates compiler stdout and stderr in memory without a byte cap (`🔬️typecheck/🟦️.ts:237–241`). Omitting file listings reduces expected output, not a proven hard output bound. Schedule it only when the main build permits the resource reservation.
