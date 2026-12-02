# Mounted XLSX Store Adapter

`xlsx-mounted-store-adapter.rs` is a ticket-only, uncompiled candidate for inclusion in the Base editor unit test module. It constructs `VcsArtifactApp<EditorApp<XlsxEditor>>` through the real manifest registry, binds the instance, loads the 64-sheet neutral case through `load_document`, dispatches a real scalar action using the vacancy revision from the mounted snapshot, settles/acknowledges through the existing registered host fixture, checks the Store history and decodes the resulting package with Calamine. The archive construction follows the existing Energy fixture. The `include_str!` case must be made accessible beside the test when integrating, and the archive artifact-kind argument and dependencies must be confirmed by compilation. No production Rust was edited and no Cargo build was started. This is not a passing smoke test or an observed Store lifecycle.

The requested cancellation acceptance remains blocked on a genuine observation seam. `ArtifactCommandSnapshotRead::take_current` moves the Store-issued read only from `ArtifactRetainedCommandJob`'s actual work input; it validates operation generation, canonical base revision, physical source, and issuer authority. The current native XLSX default reducer does not call it and does not publish an XLSX worksheet lookup progress stage. A test cannot honestly report issuer transfer or two completed lookup turns from the existing public receipt. Admission turns or elapsed maintenance ticks are not lookup turns. `advance_registered_typed_operation_within(..., 1)` can drain one real host turn and acknowledge real outputs, but its turn is not proof of one lookup work unit. The lowpoly cancellation fixture shows extraction and dispatch of the exact UI binding and draining terminal pages, effects, events, UI scopes and completions; a future bounded XLSX worker must expose a non-forgeable observation tied to its captured read and actual completed lookup before that law can run. Snapshot root identity, content revision and generation also need accessible Store observations.

The independently executable existing `audit-xlsx-array-cancel-oracle.py` was run with `repo tools exec --light python` and passed its self-check: OpenPyXL accepted an unchanged 64-sheet workbook and rejected both an array declaration and an unrelated edit. This tests the oracle, not the mounted product. A Strict-capable independent reader remains necessary. The current synchronous array reducer is a source-identified regression, not a measured red mounted test.

## Registered Base smoke

The Base editor unit module now registers `mounted_store.rs` and a neutral 64-sheet JSON fixture. Its smoke uses the registered real editor and Store archive load, dispatches `set-cell`, drains and acknowledges the mounted operation through the shared settlement helper, checks one committed history edit and reads the resulting package with Calamine. Drop pays the registered close. The cancellation law remains a separate unregistered seam in `xlsx-mounted-cancel-proposal.rs`; it must not report a read transfer or lookup stage until those observations exist.

Static checks confirmed JSON, fixture include path, module registration, key host calls, declared dependencies, and path lengths. The test has not been compiled or run. A `rustfmt` check through `repo tools exec --light rustup` unexpectedly queued a Cargo-sized 3.5 GiB grant and was cancelled immediately; no Rust parser verification was obtained. No manifest was changed. When the managed host has capacity, run from the repository root:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base --lib mounted_xlsx_fixture_scalar_smoke -- --nocapture
```

## Source admission fix

The standalone Rust module caused Base source admission to exceed its 32-file cap. The same test module is now inline in the pre-existing Base editor unit test file; the extra Rust file was removed and the neutral JSON fixture remains. Existing tests are preserved. `repo limits` reported no over-limit source and a near warning for the Base test unit at 3,538 of 4,000 active lines. The parent confirmed a Rust compiler AST parse of the consolidated file. The parent started the scoped smoke retry; no result is claimed here.

## Standalone integration target

The consolidated `--lib` attempt still failed the 32-file admission gate. The smoke is now the separate `mounted_store` integration target, using the public Base editor, model and mutation APIs with existing dependencies. The pre-existing unit source was restored and the 64-sheet fixture is retained. The target's Rust AST parse passed, its Cargo TOML registration and fixture path resolve, and `repo limits` reported zero over with the existing Base test unit near at 3,442 of 4,000 active lines. No Cargo compilation or execution was started for this change. The parent owns the scoped retry:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base --test mounted_store mounted_xlsx_fixture_scalar_smoke -- --nocapture
```

## Managed target discovery

The managed run for snapshot `101c86a27511` exited 101 during Cargo planning. It listed the four existing Base integration targets and did not see `mounted_store`. The current Base Cargo manifest parses with the fifth target and its source exists at the declared path. The earlier capture ran two incremental rounds and copied 38 files. The repository snapshot path supports an explicit manifest argument and the documented full verification switch. The retry requests both and retains the same target, test filter, storage and configuration. Exact divergence between the incremental capture and execution manifest remains under investigation.

Logs: `xlsx-mounted-base-integration-dec02.log` and `xlsx-mounted-base-fresh-dec02.log`.

### Fresh capture verification

The full verification captured `c971c012a6e7`. Compared the actual sealed lane against live bytes for the Base Cargo manifest, `mounted_store` Rust source and included neutral JSON. All three are present and match. This proves test discovery inputs for the fresh run. The managed child is still waiting for Cargo orchestration memory. The old capture lane has been reused, so its exact reason for divergence remains unresolved. See [the planning audit](xlsx-mounted-planning-audit.md).
