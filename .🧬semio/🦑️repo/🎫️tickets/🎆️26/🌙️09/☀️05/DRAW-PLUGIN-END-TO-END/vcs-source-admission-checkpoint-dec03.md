# VCS Source Admission: Checkpoint Test Consolidation

The managed source admission in snapshot `2dbba2fff7d3` rejected `semio-os-vcs-tests` at 33 files and 141,730 bytes, against the 32-file and 262,144-byte limits. The earlier explicit path traversal missed two embedded JSON inputs. Both remain intact.

Moved the complete bodies of `existing-tests.rs` and `pin-order-tests.rs` into inline `tests` modules in their corresponding companion modules. Module names, test names, imports, and fixture paths remain unchanged; the fixture macro resolves relative to the runtime manifest rather than the source file. Each removed file was only mounted by its respective companion module. Paths are at most 162 UTF-8 bytes relative to the repository root.

The parent agent ran `readRustSourceClosureV1` against the live tree with `test` and macOS arm64, Windows x64, and Linux x64 configurations. Each returned 31 files, 144,118 bytes, and 1,268 active lines, including both neutral JSON inputs. The previous managed result describes snapshot `2dbba2fff7d3`; the live helper result is a separate measurement, not a replay of that snapshot. No managed run or compiler was started for this consolidation.

## Failed snapshot comparison

The production source closure helper counted 33 files in the exact retained failed snapshot `2dbba2fff7d3`, with 31 Rust source files and two embedded fixtures. The live comparison counted 31 files, with 29 Rust sources and the same two fixtures. Both original mounted Rust test bodies occur byte for byte inside their current companion modules. The full retry remains pending.

## Managed native input checkpoint

The shared compiler timing ledger `.cache/b/r/m/timing/cargo-phases.jsonl` records PID 28758, request `3f4383bb8685af85`, as the Cargo child of managed VCS retry 6816. It recorded `store begin` and `store ready` 4.217 seconds apart, then `inputs begin` at 260.278 seconds. A bounded read of the ledger found no later `inputs ready`, `graph` or `source` record for that request at the checkpoint. A simultaneous process read found the child runnable at 90.1% CPU and with 5 minutes 45.88 seconds of accumulated CPU time after 11 minutes 12 seconds elapsed. The managed retry is live in input preparation. The corrected source closure and native test result remain distinct gates.

## Managed source admission passed

The managed retry captured snapshot `de27116d805e` with 177,556 files. It admitted the full 162-unit source plan, whose last unit was `semio-os-vcs-tests`. The admitted plan recorded 1,732 reads, 966 files and 24,337,728 bytes. The target unit added 31 files, from 935 to 966, confirming the prior failure at 33 files against the 32-file cap is resolved in the registered entry.

The matched Cargo ledger marks `inputs ready` at 749.902 seconds, `graph end` at 760.721 seconds, `source end` at 768.007 seconds and `child begin` at 793.684 seconds. Input preparation took 489.624 seconds, graph planning 10.815 seconds and source admission 7.286 seconds. Native compiler output followed. Runtime assertions still need a terminal test census.

## Input preparation timing

For a later managed retry, set `SEMIO_DIAGNOSTICS=timing` and retain stderr in the ticket’s generated log. Existing labels cover Cargo lock checks, compiler version and configuration, input admission, registry receipt and source checks, and dependency fetch. Workspace selection, some source rechecks and registry custody waits have no independent label. `SEMIO_CARGO_TIMING=1` emits broad phases that are already recorded in the durable ledger. The active VCS process continued with its original environment.

## Repair file identity check

The managed VCS snapshot receipt confirms `sha256:de27116d805e3cf5274ab1faaa5b556600cc0d9cf3994697c13e2fcd238a9dc1`. Rechecked six targeted files against both that snapshot and the retained interrupted Wasm cut `70c2b06c18de`. The two snapshots and live bytes agree for the VCS identity owner, forwarded Work test, consolidated existing-checkpoint and pin-order modules, deferred reprojection caller, and canonical operation Work owner. Matching SHA-256 prefixes in the same order are `8f80d8b38fe3bf2d`, `bc9fd28df9c2d13c`, `db70f4f68ad1875f`, `b72fda97bdc5319b`, `aa76b0e8d51d2485`, and `438e9208af9e38ee`. This check establishes the selected repair inputs. It does not assert freshness for all component dependencies or test success.

## Guard suspension and recovery

The host warden logged a pressure guard suspension for Cargo controller PID 28758 at 1796306720878. At the observed danger peak the host reported swap-out at 397.78 MB/s. Cargo PID 57274 resumed first at 1796306809846, then the controller resumed at 1796306840223, around 119 seconds after its own suspension. The same managed VCS session continued, reached 162 compiler announcements and had a runnable rustc child. No command was restarted. The deferred redo native regression separately received its 3,000 MiB grant and began snapshot capture.

## VCS native test verdict

Cargo built the prototype test target in 19m 15s and the native test process reported 49 passed, zero failed, zero ignored and zero filtered out in 0.13s. The specific regression `entity_identity::control::receiving_input_tests::forwarded_identity_uses_only_its_explicit_original_work_lender` reported `ok`. This is the green native result on managed snapshot `de27116d805e`; the earlier source boundary failure and forwarded-owner failure occurred before this correction. The managed wrapper settled with exit 0. Its final report found 131 live paths changed in the captured workspace inventory, with Cargo.lock first. The live lockfile was preserved after concurrent editing. The test verdict applies to the managed snapshot.
