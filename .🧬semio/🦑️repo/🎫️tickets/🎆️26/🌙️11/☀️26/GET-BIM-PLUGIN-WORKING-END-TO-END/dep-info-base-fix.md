# Dep-info base candidate over the path limit

## Problem
`writeInvocation` (`native-build/🟦️.ts`) probes each source owner (crate dir, workspace root) as dep-info base. A crate-dir candidate joined with workspace-root-relative sources doubles the path; `observe.kind()` -> `path()` threw "exceeds 256" instead of rejecting the candidate.

## Review
- The literal 256 was duplicated. The policy owner is `maximumCharacters` in `📏️path-envelope/🧬️schema/🔣️.json`. I exported `cargoMaximumPathCharactersV1` from `📏️path-envelope/🟦️.ts` and use it in the candidate check and in `path()` (message includes the value). Other 256 literals (`parseCargoCompilerUnitEvidenceV1`, units, capture) are untouched.
- Root base still found: when the crate candidate is invalid, the workspace-root candidate (all sources exist) stays the only base; `baseDirectory` is the root.
- `path()` still throws for real over-long inputs (absolute over-long source refused).

## Regression tests (`native-build/🧪️tests/🟦️.ts`)
- "compiler dep-info rejects a crate base whose workspace-root-relative sources join over the path limit": sources `<crate-rel>/lib.rs lib.rs`; crate base joins to over 256, root base is 247; expects `baseDirectory === root`.
- "compiler dep-info still refuses an absolute source over the path limit": rejects with "exceeds 256 UTF-16 units".
- Helper `overlongDepInfoV1` sizes the crate dir to 218 chars total so `.cargo/config.toml` probing stays within the limit.

## Results (direct bun, `SEMIO_TEST_ARTIFACT_DIR` short dir)
29 pass, 14 fail. Both new tests pass. The 14 failures are pre-existing, not touched by this change (baseline run before the fix had the same set): 8x "Original parent Script process invocation required" (tests run outside the repo launcher), "Original compiler ingress requires the repository launcher", and internal dep-info / resource-read / custody tests needing cargo or the launcher.
Note: with the ticket path as artifact dir (about 190 chars) many more tests fail on path length; use a short dir.

## Round 2: the doubled path comes from Cargo's uplifted dep-info, not a base candidate
- Real files (`.cache/b/r/m/u/l/q42e571/t/*/prototype/semio-native-transpile.d`, 3 of 7): Cargo's uplifted dep-info for the `native-transpile` bin carries ABSOLUTE sources `<root>/<crate>/<root-relative>/link/lib.rs`. Cargo translated rustc's root-relative paths as if rustc ran in the crate dir, so the absolute paths are doubled (260 chars) and have no `# checksum` lines. rustc's own `out/semio_native_transpile.d` has the root-relative sources with checksums and resolves correctly against the workspace root.
- Branch: `sourceFiles` takes every absolute source of every dep-info row without any base check. `cargoCompilerDepInfoV1` (drops the checksum-less transitive uplift once a checksummed row proves it owns the target) was only applied `this.sourceWitness && discovery`, so every other discovery run kept the uplift row and `sourceInput` -> `path()` threw. Any run where the checksummed row does not own the target through a single base (the old crate-base-via-transfer ambiguity) hit the same fate.
- Fix: `writeInvocation` applies `cargoCompilerDepInfoV1` for every discovery unit (condition `this.sourceWitness` removed). The bytes (rustc's checksums resolved against the proven base) decide; the uplift's absolute paths are never consulted.
- Regression test `compiler dep-info drops the cargo uplift whose absolute sources double the crate directory, whatever the witness`: `unit.d` (root-relative + checksum) plus `libunit.d` (doubled absolute, no checksum), no witness. Failed before with the exact stack (`path` <- `sourceInput` <- `mapBoundedV1` <- `writeInvocation`), passes now; expects only `unit.d`, base = root, input = target.
- Results: receipt tests 0 fail; native-build tests 30 pass / 15 fail. The failures are the pre-existing launcher/cargo ones plus "never takes a crate base that re-enters itself" (not mine; it injects a fake witness and is refused with "Actual component provenance source witness custody required").
- The log `guest-component8.log` predates the `reentersBase` guard (stack line 966 vs 971 now), so rerun `repo run semio-hub-bim-component:component` to confirm.
