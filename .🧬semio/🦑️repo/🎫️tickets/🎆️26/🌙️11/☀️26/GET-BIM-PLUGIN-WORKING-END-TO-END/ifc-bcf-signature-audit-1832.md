# Paired IFC/BCF Interface Audit, 18:32

The 29 preimages in `🗑️generated/ifc-bcf-publication-frontier-hashes.json` matched live source and absent targets at run `20261210T182934049Z-83559-s5zen7`. This is a point-in-time check, not authority to apply a patch. The generated patch and predicted binary remain staged; no live source was changed.

The staged producer calls the staged `StagedExport::step` returning `Option<Result<IfcExportArtifact, String>>`, so `transpose` matches that staged signature; `comments_of` accepts `&str` and returns borrowed string keys, and `ModelSnapshot` derives `ToValue`, satisfying the JSON writer bound. The ZIP `add` and `read` signatures and the `BTreeMap<String, T>` `FromValue` implementation match the reader calls. The IO manifest already owns the IFC, JSON, snapshot and inference dependencies and gates IFC testkit under its own testkit; the staged manifest adds hash and derive dependencies. The registered pair serializer and deserializer appear in the staged IO registration. These are source-level checks, not a Rust typecheck or proof of every transitive API.

The artifact methods hold the emitted IFC bytes and authored GUID index together; the paired producer invokes them with its borrowed input snapshot. The receipt digest is still producer-asserted; no external source witness or mounted publisher is wired. The public artifact method accepts a model parameter, so artifact custody alone is not independent proof that an arbitrary caller supplied the originating snapshot. Identity reconstruction and the finished pair require execution against the actual writer. Noninterruptible internal phases and memory admission remain open as recorded in `ifc-bcf-publication-frontier.md`. No new mismatch was proved, so no staged source or vectors were changed.

After normal admission and a freshly checked authentic stage with the intended patch, run these serially, checking actual test counts and stopping on the first failure:

```text
repo stage cargo <stage> --store=shared --configuration=prototype -- test -p semio-s-artifact-bim-model-io --lib --features testkit pair_publication_tests
repo stage cargo <stage> --store=shared --configuration=prototype -- test -p semio-s-artifact-bim-model-io --lib --features testkit registered_pair_restores_authored_identity_and_rejects_tampering
repo stage cargo <stage> --store=shared --configuration=prototype -- test -p semio-s-artifact-bim-model-viewer --test ifc4 --features testkit tests::bcf_selection_resolves_to_the_emitted_wall_in_both_ifc_schemas -- --exact
repo stage cargo <stage> --store=shared --configuration=prototype -- test -p semio-s-artifact-bim-model-io --lib --features testkit registered_bcf_checks_cancellation_before_and_between_ifc_stages
repo stage cargo <stage> --store=shared --configuration=prototype -- test -p semio-s-artifact-bim-model-v1 --lib --features testkit the_mounted_issues_command_downloads_a_bcf_archive
```

Require two publication tests, one paired reader test, and nonzero counts for each other filter. Capture real Rust outputs under authorized custody, compare through independent IFC and BCF readers, reconcile any fixture changes, and then run non-blessing regressions as described in `ifc-bcf-artifact-bound-audit.md`. These commands were not run in this audit, and the placeholder stage is not a verified existing stage.
