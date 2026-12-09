# Function-pointer identity audit and explicit ids, 2026-12-09

## Hazard
A function pointer has no defined identity: generic or cross-crate-inline functions get one instance per codegen unit or crate in an optimized build (opt-level 3, 16 codegen units, no LTO), so `fn_addr_eq`, `as usize` and `*const ()` of "the same" function can differ. Registries that decided "conflicting registration" or "changed template" by address gave false verdicts only in optimized builds (the FEM boot failure was the first instance, see `fem2d-optimized-boot-invariant-2026-12-09.md`).

## Sites, fixes, tests

| Mechanism | Site | Explicit identity now | Test |
|---|---|---|---|
| dsl idiom hooks | `dsl/idiom` `same_language` compared `canonicalize/classify/complete` addresses | the hooks' stable `lang` id (already compared) | `dsl/idiom` unit `language_registration_identity_is_the_explicit_lang_id_never_a_function_address` (twin addresses equal, other lang id conflicts) |
| store snapshot codec | `store/io` `ArtifactSqliteSnapshotCodec::identical_to` (export, import, export_file, import_file addresses) | `schema` + `snapshot_type` (TypeId) + file capabilities present | `document_codec_identity_is_the_explicit_schema_and_native_identity_never_a_function_address` |
| store document codec reference | `store/codec` `same_document_codec` (`compile_dsl`, `print_mirror`, `edit_text_from_envelope`, `apply_ops_binary`, `replay_envelopes`) | schema, extension, `native_identity` (TypeId or guest package), snapshot codec; the reference ops are pinned by that identity | same test (twin `replay_envelopes`) |
| dialect migration | `store/codec` `same_dialect_migration` (`migrate_pack`) | dialect pair + fidelity | `dialect_migration_preflight_and_batch_commit_are_conflict_free_or_noop` extended with a twin `migrate_pack` |
| composer entry | `store/codec/lifted/io` `same_composer_entry` (`compose`) | `writes` + `reads` dialects (the registry key) | covered by the registry key laws (see below) |
| subset validator | `same_subset_validator_entry` (`validate`, `validate_snapshot`) | `dialect` + snapshot capability | covered by the registry key laws (see below) |
| io mechanism | `io/io-mechanism` `same_io_entry` (`sniff`, `run`) | hop (`from`, `into`, fidelity, direction), sniff capability, serializer `id` | `owned_serializer_factory_identity_is_part_of_registration` (twin with the same serializer id and other function addresses is equal; other ids differ) |
| owned serializer | `io/serialization/owned` `OwnedSerializerFactory` (`demand`, `admit`) | new `id: &'static str` (draw `draw.export.*`, puzzle `puzzle.2d.export.json`) | same test |
| media handlers | `plugin/declaration/host-media-handlers` `identical_to` and `HostMediaExecutableIdentity(usize)` | descriptor id, kind, target; `HostMediaExecutableIdentity` is now the executable kind without any address | `host_media_identity_is_the_explicit_id_never_a_function_address` (builder tests) |
| inference executables | `plugin/declaration/lifted/inference` `identical_to`, `executable_identity` (`*const ()` of the fn) | `ArtifactInferenceServiceMetadata` (artifact kind, inference schema, versions) and executable kind | `artifact_inference_registry_rejects_any_conflicting_duplicate` (twin addresses equal, other metadata conflicts) |
| executable capability identity | `plugin/identity` `ArtifactExecutableIdentity(usize)` from `from_function` / `from_function_pointer`; stdio contract `ArtifactExecutable::from_function_pointer` (idml x2, gltf, native codecs, bundled-definition test) | `ArtifactExecutableIdentity::named(id)`, a `const` FNV-1a hash of the explicit executable id; `ArtifactExecutable::named(id)`; both address constructors are gone | stdio `every_bundled_artifact_definition_assembles_without_violations`, inference test above |
| plan registration | `plugin/declaration/registration` `plan_cold` in two registries | `roster` (mutation id and shapes, already compared) | existing contribution registry laws |
| relay origin registry | `post-turn-relay/native/origin-registry` compared `acquire/resolve/release` against private fns | `cache_identity` + `package_hash` (already compared) | existing relay origin laws |
| hub and gis/vcs codec laws | tests asserted `fn_addr_eq` of generic fns across crates | `native_identity` and reference presence | updated in `open-target-laws`, gis and vcs `native-codecs` tests |

## Deferred: clock callbacks
About 48 comparisons of `fn() -> Option<u64>` (job context/source/capture/worker authority/continuation, actor retained turn, interpreter, media slots, store cursor, trace `install_exact_clock`, geometry inference, neural evaluation, compute parameters). The type appears in about 220 signatures in about 85 files across the framework, products and plugins. Giving it explicit identity means replacing the type with a descriptor `ClockSource { id, now }` and changing every call `clock()` to `clock.now()`. In the live shared worktree that cannot be done halfway without breaking every peer's build, so it was not started. The `#[inline(never)]` stopgap on `default_now_us`, `default_now_ms`, `logical_now_us`, `try_now_us`, `default_clock_us` and `browser_now_us` therefore stays: each canonical clock is one non-generic function with one address in every profile. Recommended own ticket: `ClockSource` descriptor in the trace crate with `PartialEq` on `id`, then remove the stopgap.

## Also checked, sound
`ptr::eq` on a `static` vtable (thread wake), `Arc::as_ptr`/`value.get() as usize` data identities, `as usize` of data pointers, `transmute` of a native symbol address (node native). None compare function addresses.

## Results
See the results block at the end of this file.
