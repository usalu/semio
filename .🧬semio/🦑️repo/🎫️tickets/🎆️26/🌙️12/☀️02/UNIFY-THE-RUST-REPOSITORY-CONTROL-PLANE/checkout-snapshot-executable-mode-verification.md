# Checkout Snapshot Executable Mode Verification

The frozen release check now compares every captured regular file's SHA-256 and executable classification. The row parser requires exactly four fields for regular files and rejects malformed rows and duplicate paths, including a file and link with the same path. Compiler receipt checks still receive the same path-to-SHA-256 projection.

The finite native worker publishes a version 2 observation containing the digest and executable classification for each path. The observation comes from the same descriptor stamp checked before and after the read and against the current pathname. The native fast path adds no JavaScript metadata lookup per observed file. An empty version 2 request checks support on the same endpoint. A prior verified executable must answer that probe before the release verifier selects it. An unsupported prior executable, unavailable batch, or null file observation falls back to the local reader. Build cache and snapshot digest consumers project the digest from the same observation.

The TypeScript reader checks the path and opens a no-follow, nonblocking descriptor where those flags are available. It binds the hash to a regular file's identity, extent, timestamps and mode, checks that the current pathname still identifies that file, and rejects links and replacements. Both readers match the capture rule of any POSIX execute bit and an explicitly false executable classification on Windows. The source verifier still runs inside the artifact owner's precommit callback.

## Physical regression checks

- The macOS process test compared both readers with independent Node/OpenSSL SHA-256 and operating-system mode observations. An unchanged two-file tree passed, removing all execute bits from `run.sh` reported `run.sh`, adding only the other execute bit to `plain.txt` reported `plain.txt`, and moving `run.sh`'s execute permission from its owner to other users preserved its executable classification. The new native worker reported both files in every case.
- The same test checked capability rejection with the actual prior optimized binary. It also checked malformed and duplicate rows, a byte-only mutation, and a final-component symlink introduced between enumeration and native observation. The publication test exercised the real artifact owner's fallback callback. Publication refused both mode-only mutations and retained the previous binary and receipt bytes. [Process proof](prove-snapshot-executable-mode.ts)
- All 57 macOS filesystem workspace tests passed. The new deterministic test changes only permissions inside the descriptor byte visitor and verifies that the reader returns a conflict. The source inventory worker also passed the real pipe tests for cancellation (130), unfinished input (75 after 8.07 s), and malformed input (2).
- The native source inventory package passed Cargo checks for `x86_64-pc-windows-gnullvm` and `x86_64-unknown-linux-gnu`. Platform execution was on macOS. Bun test startup stalled in the workspace's `openat` lookup, so the integrated TypeScript and real-worker process proof ran through Node 24.15.0. The maintained fixtures cover the same mode cases.

## Full retained checkout

All four checks passed against the same retained cut `824e1f982b8c` with 173,373 regular files, 316 links and 1,795,654,321 file bytes. Both native runs used 170 batches and obtained 173,254 physical observations. The remaining 119 paths used the local fallback.

| Reader | Prior byte check | Digest and executable check |
| --- | ---: | ---: |
| TypeScript fallback | 36.942 s | 60.047 s |
| Native with local fallback | 17.947 s, optimized prior | 20.753 s, development candidate |

These are sequential wall-clock measurements made with the retained checkout. The native measurements used different build profiles, so they do not isolate the cost of the transport change. The local reader now checks the descriptor and pathname in addition to hashing. Candidate SHA-256 was `14677dbab6e0a2b44c7bfd8b6baa847d89d9a5c277f43ba08c079ed6b257db3b`. Prior worker SHA-256 was `e6a6e740d1160ca0645421aa9081622041cbf93864da586231205400b0a16a9d`. [Measurement driver](measure-snapshot-executable-mode.ts)
