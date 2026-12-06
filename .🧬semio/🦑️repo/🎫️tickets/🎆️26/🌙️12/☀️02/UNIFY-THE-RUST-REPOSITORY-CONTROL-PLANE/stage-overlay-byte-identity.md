# Stage Warm Overlay Byte Identity

## Reproduction and behavior

Three neutral cases ran through authoritative Stage journal rows, Stage full refresh and Land full refresh. In the predecessor, all three routes missed two physical changes. One fixture rewrote live bytes at the same length and then restored the modification time. The other rewrote the retained overlay at the same length and restored its time. Python and the system diff agreed on both stale paths. The unchanged file kept its physical identity.

A reported journal row now refreshes a regular file even when its size and timestamp match. On a full walk, metadata selects which files need exact comparison. The existing admitted Repo executable compares both files under descriptor-anchored workspaces in bounded cohorts. It returns one verdict per path, and the caller rechecks both physical stamps before using that verdict. An unavailable or unproven native result uses a bounded portable reader. Full walks yield periodically, and the overlay writer remains held through completion. Stage withdraws its journal cursor before mutation and republishes only after the refresh succeeds. A changed regular file is prepared as a private sibling and published after checking the source, destination and parent. A multiply linked previous file keeps the unrelated link and its bytes. The APFS cold directory clone remains the existing path.

## Native, ownership and cancellation checks

Frozen macOS CLI SHA-256 `8469ad52b13a98918a020a75f7e8c2d6504e9d485f332336ef1a71de0b6a8b08` compiled in 35.36 seconds after standard 3,584 MiB admission. The worker matched Python on all three neutral values and preserved all six file identities. It refused four invalid or overlapping requests. A symlinked ancestor yielded an unproven result and exposed no bytes. SIGINT during a held stdin request exited 130 in 36.1 ms with empty stdout.

After the native process compared two files, an independent process rewrote the source with the same length and restored its timestamp before the comparison returned to Stage. The caller refused the stale response, preserved the retained file and its inode, and repaired it on an ordinary retry without the injected race.

The actual Stage overlay lifecycle confirmed two- and three-file fully verified native cohorts. It applied an authoritative same-length edit, preserved an unreported change until the journal forced a full walk, restored staged writes, and resumed journal use after an interrupted refresh. The complete Stage, change-sync and Land overlay suites passed **29 tests and 1,274 assertions** on macOS, including exclusive ownership and hardlink isolation. The native-capable and portable-only invocations both passed the complete suite. Managed strict TypeScript completed on five stable authored roots with zero diagnostics.

Locked physical source audits passed macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. The Source inventory owner used 72,329 bytes on macOS and 68,566 bytes on Linux and Windows. The Filesystem Workspace owner used 168,339, 169,542 and 165,002 bytes respectively. Native execution and cancellation were measured on macOS.

## Matched full-walk performance

Six interleaved runs refreshed independent writable clones of the same sealed graph domain after altering one file at the same length and timestamp. Clone time and the independent post-run oracle were outside the timed interval. The oracle inspected all **2,545 entries** and every run matched the prepared source digest `55cf1784b4023b669dca3d7d984c53ca024e8ccd2e1cd88e5d666d79429b7794`. Each native refresh used one cohort with all **1,527** candidates physically compared.

| Byte comparison owner | Three ordinary full-refresh samples | Median |
| --- | --- | ---: |
| Portable exact comparison | 914.7, 917.5, 1,001.4 ms | 917.5 ms |
| Bounded native comparison | 267.2, 362.3, 400.4 ms | 362.3 ms |

This measures the retained overlay refresh with exact byte verification. The old metadata-only skip reproduced the wrong file and is excluded from the correctness-matched median.

[Exact materials](stage-overlay-byte-materials.txt) · [Native worker oracle](verify-stage-overlay-native.py) · [Stage lifecycle witness](verify-stage-warm-actor.test.ts) · [Physical source race](verify-stage-overlay-race.ts) · [Matched benchmark](compare-stage-overlay-bytes.ts)
