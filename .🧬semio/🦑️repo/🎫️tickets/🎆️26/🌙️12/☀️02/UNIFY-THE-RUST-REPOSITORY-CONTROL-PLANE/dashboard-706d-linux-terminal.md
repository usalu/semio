# ARM64 Linux standalone dashboard qualification

The Linux qualification uses immutable Source `706d83b4acab0bc6c99ffc3162c16d932a1f7f9dcdb9486b0cb6c2f45bf76b56`. The ticket held the optimized macOS standalone and an earlier Linux ARM64 debug standalone. The earlier ELF SHA-256 `5b74f8e4b593fbcf14b7897780fd994678d9297b92e2d04c84eb2258a3e5a6f4` has 52 actual Linux terminal test results and stays distinct from the new optimized Linux subject. [Earlier Linux runtime evidence](dashboard-native-linux-verification.md) · [macOS release evidence](dashboard-706d-terminal-qualification.md)

The Linux release plan contains 265 units and 210 first-party packages. Its cross-link was admitted with one job and 3,584 MiB. The disk gate observed 6,887,968,768 free bytes against the 4 GiB floor before compiling. Cargo finished the optimized release profile in 9 minutes 9 seconds. The 14,850,976-byte result has SHA-256 `65b6fbf8ed7afecd40be0911b23abfded98d37a7fa923c620edc41ba785cba24`. Its ELF program headers identify an ARM64 executable without a dynamic interpreter. The Linux and macOS binaries share the exact Source and Cargo lock and have distinct executable digests. [Linux build receipt](🗑️generated/routes/706d83b4acab-dashboard-linux-subject.json)

The selected Linux test exercises the actual keyboard path in English and German. It launches the Bun receipt fixture, types a unique input, requests Stop, and verifies the fixture's exit 23 and cancellation output. It reattaches to the exact session both before and after the workspace daemon restarts. The guest runner checks the sealed fixture paths and both executable digests before boot. It uses a disconnected Linux kernel and a 512 MiB guest under ordinary host admission.

## Optimized Linux dashboard

The exact release ELF passed in the actual ARM64 Linux guest with the 706d test driver. The selected case completed in 5.03 seconds. Both language paths observed the expected cancellation receipt and matched it to the same task after daemon restart. The virtualizer returned exit 0. Linux recorded 304,124 KiB minimum available memory and zero OOM kills. An independent post-run check rehashed all 24 recorded inputs and the guest serial log and matched the compiler's Source and Cargo lock to the macOS record.

| Metric | English | German |
| --- | ---: | ---: |
| Cancellation receipt | 120.57 ms | 127.14 ms |
| Fresh reattachment | 173.10 ms | 180.51 ms |
| Reattachment after daemon restart | 165.52 ms | 179.17 ms |

These are single observations for the selected local Bun fixture. The guest exercises the standalone with native Linux PTY support. A same-source Linux public Repo release paired with the dashboard, named fleet worker acceptance, and Windows ConPTY are separate checks. [Exact release guest receipt](🗑️generated/routes/706d-dashboard-linux-sealed-release.json)

## Retained Linux dashboard

The retained development ELF passed the selected case with the newly compiled 706d Linux terminal driver `5ce35f5ca9d5b3f77b24ecf028672ac4838d2ebee0aa856f16e2573a5a2d5e62`. The real Linux guest exited 0 after the 6.18-second test. The kernel reported 300,740 KiB minimum available memory and zero OOM kills. English and German displayed the receipt after keyboard Stop in 124.76 ms and 127.86 ms. Reattachment after daemon restart took 167.35 ms and 166.57 ms. [Guest receipt](🗑️generated/routes/706d-dashboard-linux-retained-debug.json)

[Standalone source and build verifier](qualify-sealed-dashboard-local.py) · [Linux terminal driver build](build-706d-linux-dashboard-driver.py) · [Guest verifier](verify-706d-linux-dashboard.py)

## Retained history keyboard performance

A fresh disconnected ARM64 Linux guest passed the selected bilingual retained-history case against the same optimized 706d standalone and retained journey driver. Each locale loaded 128 terminal sessions and 32 MiB of archived logs, filtered to session 127 from the keyboard, and opened its exact output receipt.

| Guest observation | English | German |
| --- | ---: | ---: |
| First useful frame | 43.1 ms | 41.4 ms |
| Filtered session displayed | 407.2 ms | 402.2 ms |
| Exact receipt displayed | 447.9 ms | 443.5 ms |

The 512 MiB Linux guest recorded 286,312 KiB minimum available memory and zero OOM kills. The fixture reader source has changed since the 706d driver was compiled. This run used its retained executable and checked the current runtime fixture hashes before and after the guest. The selected neutral history fixture matches the 706d driver receipt byte for byte. [Guest inputs, measurements and transcript](🗑️generated/routes/706d-dashboard-linux-retained-history.json) · [Reproduction driver](verify-linux-dashboard-retained-history.py)
