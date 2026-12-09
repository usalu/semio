# Stdio BIM native test route

The managed `repo test-file` CLI run `20261209T101829129Z-59870-fy5kee` exited 1 before assertions because its nested Cargo command reached the TypeScript implementation refusal `Cargo runs only through the native repo binary`. This is not a test failure or a six-case verdict.

The current native `test-rust` dispatcher handles `--no-merge` when its embedded policy matches the live policy and no snapshot-control environment variables are set. It discovers Cargo metadata, selects a named package/integration target, invokes its own executable as `repo cargo --store=shared --configuration=prototype -- test -p semio-hub-stdio-bim --test <target> --no-fail-fast -- <exact names> --exact`, and requires observed `ok` for every named harness case. It does not go through the TypeScript test-file Cargo edge. Its guard can decline to the generic route if its policy or environment fails; a silent fallback is not evidence that the native route was taken. The actual current binary, source selection, capture/ownership and normal capacity receipt must be verified on a real run. No build was started here.

Two calls (different harnesses cannot mix) select the six cases:

```sh
repo test-rust --no-merge --json \
  semio-hub-stdio-bim::registered_surfaces::the_assembly_registers_the_apps_of_the_committed_descriptor \
  semio-hub-stdio-bim::registered_surfaces::every_registered_dialect_has_exactly_one_editor_and_one_viewer \
  semio-hub-stdio-bim::registered_surfaces::the_assembly_registers_the_ifc_and_bcf_standards_of_the_building_artifacts \
  semio-hub-stdio-bim::registered_surfaces::the_hosted_kinds_and_activations_match_the_committed_descriptor

repo test-rust --no-merge --json \
  semio-hub-stdio-bim::ifc_round_trip::the_official_ifc4_samples_import_and_export_with_the_contract_entity_counts \
  semio-hub-stdio-bim::ifc_round_trip::the_ifc4_codec_refuses_an_ifc2x3_file
```

Require two exit-zero JSON verdicts, the six distinct observed harness `ok` lines and no ignored/missing tests, together with the managed Cargo source/provenance bound to the intended current source and any relevant generated descriptors. The installed binary may be stale or lack this native dispatcher, and the support for multiple exact libtest filters must be demonstrated by the actual run; if not, issue the same six paths individually. A successful descriptor pair check is not a test verdict.


## Current managed native compilation

The physical repo generation `21d67319…` selected the normal `🌎️hub/Cargo.toml` workspace with `repo cargo --store=shared --configuration=prototype -- test --manifest-path 🌎️hub/Cargo.toml -p semio-hub-stdio-bim --test registered_surfaces --test ifc_round_trip --no-fail-fast`. Fresh native run `20261209T132437397Z-2655-w2itl4` left its capacity queue and was compiling real native Rust units by 13:46 UTC. Its 3,409 MB grant was active with one job. Warden reported calm protection, and the separate strict browser descriptor build was still active. The native run has no assertion verdict yet.

Before the Stdio crate emitted, a selected-input record covered its manifest, root Hub lock, library entry, two harness sources, descriptor, hosted fixture and four IFC fixture inputs. The record has 11 rows and SHA-256 `cfa6fe4ce6f60fe988064138a37eb930fa4f0583b2f4b5294d560343f86d17b1`. Recheck those bytes after the harnesses execute. They are direct harness evidence and do not stand in for the full compiler dependency closure. Tool runs `20261209T134717128Z-34114-hvgww1` and `20261209T134722775Z-34296-4v3yb0` record those checks.
