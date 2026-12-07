# Control plane progress through 03:51 CET on 6 December

## Delivered

The signed ARM64 macOS release from source snapshot `706d83b4acab` passed English and German smoke checks, MCP negotiation with the official SDK, and the 50 ms startup budget. It took 74m14s to build. The strict run measured 10.7 ms wall time. Median warm MCP dry-run latency was 12.89 ms. This is a private qualified artifact. The installed binary is still the prior release. [Release evidence](successor-source-custody-qualification.md)

Subsequent development binaries qualified six native tool verifiers plus Python and Python Oracle. The Python/uv comparison took 1.63 s in English and 1.53 s in German, versus 44.32 s and 22.84 s on the retained route, one paired sample per language. Wildcard tool discovery now allocates 27,762 bytes before returning the first of 512 installations, down from 563,310 bytes. Eighty macOS public CLI invocations preserved output across both report formats. [Tool verification](native-archive-version-verification.md) · [Python](native-python-version-verification.md) · [Discovery](wildcard-tool-discovery.md)

## Problems and repairs

Cargo rejected an inconsistent root lockfile. The offline resolver reproduced the two incorrect dependency edges and generated the correction. The fresh Linux build subsequently reached SQLite and exposed an absent target C compiler on the default path. The qualification now selects the existing ARM64 musl compiler wrapper and LLVM archiver explicitly. The corrected rebuild finished in 4m06s. An earlier Linux binary passed eight public inventory cases and the updated resolver passed the physical Linux regression. Windows has a cross-linked test executable and awaits native execution. [Lockfile evidence](workspace-lock-cargo-ownership.md)

## Execution and forecast

Four of four agent slots have assignments covering Linux qualification and integration, inherited graph reads, Bun/Node verification, and the human dashboard journey. At 03:47:10 CET a host-wide sample recorded ten logical CPUs, 0% idle, a one-minute load of 21.89, and 120 MB unused RAM on a 16 GiB machine. Free disk was 5.75 GB. This sample includes services and other processes. The Linux invocation requested two jobs. The scheduler admitted one and reserved 3,584 MB. The first retry had already passed two jobs to Cargo. Subsequent runs now cap Cargo parallelism at the admitted job count. Reclaiming closed build intermediates previously recovered 813 MB while preserving the signed executable.

The Linux guest inventory receipt is complete. Next are the public inherited-graph and Bun/Node receipts, followed by the same-source dashboard keyboard launch, cancellation and replay check. Bun and Node have passed controlled path selection, cancellation and single-parent-grant cases. Installed comparisons and a dashboard build against the sealed source are in flight. I expect the verifier results first, within this work session. Dashboard timing depends on the standalone link and the restart journey. The overall migration still needs native Windows and actual named-worker acceptance, and the remaining command inventory has no comparable measured throughput. A full completion date would be speculative. [Dashboard evidence and remaining journey](dashboard-workflow-evidence-reconciliation.md)

## Improvements for future developers and agents

1. Give each command one typed Rust implementation shared by the CLI, dashboard and MCP. Keep grant ownership, progress, cancellation and receipt publication in the domain implementation. Verify every public surface against the same language-neutral fixtures.
2. Make build profiles own their target C compiler, sysroot, archiver and linker. Validate the complete toolchain before taking a long compile grant. Resolve each Cargo workspace's lockfile independently in a cheap presubmit check.
3. Cache compiler outputs by source, target and toolchain identity. Share immutable artifacts, serialize only producers of the same artifact, and reuse the exact signed binary across qualification suites. Reserve memory and jobs against observed pressure.
4. Keep a machine-readable command matrix recording native implementation, public behavior, bilingual parity, cancellation, platform and exact executable digest. Schedule missing proofs directly from it. Track cold launch, first useful frame and tail interaction latency separately.

## Command inventory

The sealed macOS source declares 38 root command rows and 34 build operation families. Of the build families, 29 declare at least one native handler. The working checkout declares 38 root command rows and 34 build operation families. Of the build families, 29 declare at least one native handler. These figures describe dispatch declarations. Each conditional handler can still delegate specific arguments or platform cases. Counting declarations as finished commands would overstate progress. [Command scope and ownership](public-command-migration-denominator.md)

## Linux public inventory qualification

The current ARM64 Linux public CLI compiled in 4m06s after explicit target C toolchain selection. Frozen SHA-256 `0bc9e95f3ad12540d3873e21a81320b9e0fa3456a346dfae527dcd34c7d03aca` passed all eight combinations of early, late, missing and missing-interpreter lookup in English and German against a real Linux 6.18.60-0-virt aarch64 guest. Each combination exercised JSON diagnostic order and localized text output, 16 public invocations in total. All four selected source witnesses matched before and after compilation. The older Linux binary independently passed the same 16-invocation harness. This verifies public inventory on ARM64 Linux.
