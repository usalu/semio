# GEN result (13 Dec 2026): share-generics admission scoped to wasm32-wasip2 rustflags

## Done
Freeze checked: `FLIGHT 69 VIEW READY` (06:58) was present before the edits.
- Schema first (`admission/🧬️schema/🔣️.json`): `share-generics=yes` removed from the global `unstable` list; new `scopedUnstable` rows `{flag,value,receiver,target}` own it for receiver `rustc` and target `wasm32-wasip2`; `owners.scoped` names that list as the declaring path in refusals.
- `admission/🟦️.ts`: `admitCargoCompilerFlagsV1(flags,receiver,target?)` admits a scoped flag only on an exact row match; `readCargoCompilerConfigurationV1` derives the target from `target.<triple>.rustflags` paths only (build, profile, env and rustdocflags carry none, so they refuse); `admitCargoEffectiveCompilerFlagsV1` passes the target only when the flags are the authored ones (env override has no authority for scoped flags). Ingress environment admission is unchanged (no target, so env-supplied share-generics is refused).
- Tests: `wasip2-generics.test.ts` expected a message text that exists nowhere ("Unowned Cargo compiler configuration flag"); it now expects the typed `UnownedCargoCompilerFlagErrorV1` (and "Authored Cargo compiler flags required" for non-authored flags). Sibling `🧪️tests/🟦️.ts`: the assertion that an env override of the wasip2 flags is admitted now expects the typed refusal (contradicted the new fixture row wasip2/exact/override = refused); added an override case without the scoped flag that is still admitted.
- `.cargo/config.toml` (staged): `[target.wasm32-wasip2] rustflags` sets `-Z share-generics=yes` and agrees with the schema; not edited. The schema, not the config, was the gap (m07 refusal came from old code without the flag).

## Verified by
`repo test-file` on admission `wasip2-generics.test.ts` 2 pass / 0 fail; admission `🧪️tests/🟦️.ts` 4 pass / 0 fail; ingress `🌍️environment` `🔣️.json`-suite and `issued.test.ts` 2 pass each.

## Not done
- Ingress `⚙️configuration/🧪️tests/📮️order.ts` run was started and not awaited (slow, only imports the effective admission).
- Unit-cache interface schema also lists `share-generics` (separate allow list for rustc args of cached units); not touched.
- Rust twins: none exist for this admission.
