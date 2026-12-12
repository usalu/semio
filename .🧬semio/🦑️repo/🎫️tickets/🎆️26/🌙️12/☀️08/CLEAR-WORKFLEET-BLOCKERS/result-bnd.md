# Lane BND: source boundary early check + embedded-data rule (12/11)

## Done
- Root cause of the late failure: `repo cargo` (native verb) never ran the TS source admission; only the nx/units install path did, and `repo limits` counted differently.
- Rule (embedded data): the boundary bounds authored Rust (as active lines always did). Files reached by include_str!/include_bytes! count toward neither maxSourceFiles nor maxSourceBytes; they have their own closure ceiling (256 files, 16 MiB, `rustEmbeddedCeilingV1`), refusal key `source.embedded-exceeded` (en/de). capacity-decision is now 101 KB authored, the 160 KB schema no longer counts.
- One counter: `rustSourceCountsV1` (native-build/📥️source/🟦️.ts) used by admission (limits + read budgets split authored/embedded), `repo limits` crate measure, and the early check. Per-file physical caps use `rustSourceFileCeilingV1`. `read(path, embedded)` callback flag added to `readRustSourceClosureV1`. Re-exports in packages/typescript shims. Texts: boundary-exceeded rewritten (old remedy told people to embed less; wrong under the new rule).
- Early check: new `🏃️process/🦀️cargo/🚧️boundary/🟦️.ts` (`admitCargoBoundaryEarlyV1`), called from `runRepositoryCargoCommandV1` and `runRepositoryCargoTests` before the native verb. Selects `-p` crates (or cwd manifest), entries by verb/flags, measures via `limitsMeasureCrateV1`, throws the admission's own `source.boundary-exceeded` / `active-lines-exceeded` / `embedded-exceeded`, warns at 90 %. `limitsRefusalV1` + `limitsAdmitCratesV1` in limits/🦀️crates.

## Verified-by
- New tests: boundary 5/5 (flags, authored refusal with fs size, embedded exempt, ceiling, warning); admission +1 (12 pass; the 1 failing test needs a repo invocation envelope, unrelated); source 50/50; limits crates 10/10, limits 13/13. repo typecheck of 4 touched files: 0 errors.
- Live: early check on semio-framework-value-retirement refuses (17 files, 263113 bytes) like flight 51; capacity-decision passes.
- texts test has 2 failures from peers' keys (build.warden en==de, nativeBuild.namespace-path-unowned unused), not mine.

## Not done
- Not run through the installed `repo` binary (needs install). Rust twin of the closure walker (📥️source/🦀️.rs) does not enforce the boundary; no change needed.
- Transitive path dependencies of the selected crate are not measured early (only selected crates).
