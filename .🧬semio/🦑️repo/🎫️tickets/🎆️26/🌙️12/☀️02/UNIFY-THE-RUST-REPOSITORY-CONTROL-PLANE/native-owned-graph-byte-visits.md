# Native Current Graph File Reads

The early Rust `repo graph --graph-policy=current --tool=semio --json` and `--file` routes already hold one generation read. They invoke no Bun or captured command Source on an eligible current generation. The old 8–10 second report with two to six seconds of materialization describes the previous runtime handoff. Fresh, pinned, stale or otherwise unsupported commands still use the established original reader. Outputs and file publication remain contingent on the final Store and Source verification. `--file` acquires the separate Diagnostics writer after the graph settles and uses the existing checked atomic publisher.

## Exact public baseline

The frozen debug binary `8e852f948181fd76502cdfe26063508647ec1491c9e7df373383a7bc34423302` passed 25 assertions using a genuine private physical Graph and Diagnostics Store with contracted input inventories. The English and German CLI produced the same 11,506-byte original document. Diagnostics publication checked byte parity and interrupted while a retained Diagnostics writer held the destination. The interrupted process preserved the earlier report and returned 130. Both public paths report native ingress and have no script phase.

| Sample | Elapsed ms | Aggregate source capture ms | Implementation/source custody ms | Held generation read ms | Final implementation recheck ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| English stdout | 1,078.3 | 191.8 | 630.4 | 61.1 | 30.2 |
| German stdout | 1,109.9 | 172.8 | 775.4 | 67.8 | 33.0 |
| English Diagnostics file | 934.7 | 191.7 | 516.2 | 55.6 | 22.4 |

[Physical baseline and profiling](🗑️generated/physical-graph-streamed-current-baseline.log)

## Bounded owned file visitor

Graph Store leaf reads used four anchored filesystem path opens for one immutable source: preflight file facts, the initial byte descriptor, its same-name recheck, and the final duplicate facts. The generic Workspace operation now admits a single-link regular file and optional exact backing device directly against the first descriptor. It applies the byte limit before callbacks, checks cancellation throughout, compares the full stamp on the held descriptor and the file now named by the original path, and verifies the exact observed byte count. The Store rejects a race before accepting any graph output. Initial source material reads likewise share their verified facts with the initial byte descriptor. Reopens against prior observations and final producer/registry/reservation checks remain independently required.

Nine shared neutral physical cases exercise expected bytes, the configured extent, missing entries, hard links, foreign device, same-byte pathname replacement, mutation during streaming and cancellation before and after the first callback. The Windows observer denies delete sharing, so a simultaneous rename must fail on that platform while the original read completes. The independent Python operating-system oracle passed 9/9 POSIX cases. The native suite includes additional non-following link-component checks. [Neutral fixture](../../../../../../../🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🧪️tests/physical-read.json) · [Independent oracle](🗑️generated/routes/graph-owned-byte-oracle.log)

[Exact source roster](native-owned-graph-byte-visits-materials.txt) · [Physical hashes](🗑️generated/routes/native-owned-graph-byte-visits-materials.json)

## Physical source bounds

The strict audit used the existing locked compilation graph and exact per-unit compiler cfg with unmodified generated source map. All 383 first-party units passed on each of macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. Workspace used 158,168, 159,371 and 154,831 source bytes respectively. Graph registry used 177,961 bytes on each, and Store used 213,751, 181,491 and 172,312 bytes respectively against the unchanged per-crate limit of 262,144. This measures the production closure and its bounds. Runtime results are from macOS only.

[macOS](🗑️generated/routes/native-owned-graph-macos-audit.json) · [Linux](🗑️generated/routes/native-owned-graph-linux-audit.json) · [Windows](🗑️generated/routes/native-owned-graph-windows-audit.json)

## Native tests

The host admitted a 768 MiB test command. The framework workspace ran its 61 native filesystem tests. The repository workspace ran its 16 Store and eight GraphRegistry tests. All 85 passed. Three GraphRegistry tests that require explicit physical inputs were left opted out by their suite. The public Graph comparison uses its actual private publisher and Source authority separately.

[Filesystem tests](🗑️generated/graph-owned-framework-tests.log) · [Graph Store and Registry tests](🗑️generated/graph-owned-repository-tests.log)

## Isolated physical read performance

Both native algorithms visited the same nested APFS filenames eight times in alternating order. The first turn was excluded from each warm summary. A separate Python oracle generated the exact byte count and running checksum, and both readers matched every sample. The benchmark links the tested Workspace library and replays the prior Graph Store path exactly through its existing APIs.

| Files | Bytes | Prior median (warm range) ms | Owned median (warm range) ms | Change |
| --- | ---: | ---: | ---: | ---: |
| 256 | 122,642 | 17.18 (16.72–17.57) | 8.90 (8.27–11.00) | −48% |
| 768 | 368,146 | 55.37 (50.92–62.10) | 27.51 (23.83–30.75) | −50% |

These isolate physical filename and descriptor work. Command time also includes authenticating the producer, registry, Store and report publication.

[256-file samples](🗑️generated/routes/graph-owned-microbench-256.json) · [768-file samples](🗑️generated/routes/graph-owned-microbench-768.json)

## Paired public command and SDK

The integrated debug build `293fd497374b91ee49fb6ebdfd734a6f6a4c556f2f5fc898ab4de12d83322c2b` completed normally in 2 minutes 9 seconds. It ran against `8e852f948181fd76502cdfe26063508647ec1491c9e7df373383a7bc34423302` on the same held contracted generation and physical Diagnostics Store. The test alternated binary order over five rounds. Each round executed ordinary stdout and Diagnostics `--file` on both binaries and checked the exact stdout bytes, the original report bytes and native ingress. The whole test passed 120 assertions, including English/German fixture parity, the authenticated Diagnostics contention test with exit 130 and the official MCP SDK 1.32.1 client's structured Graph result and notices. No sample entered the retained command Source route.

| Phase | Prior stdout median (range) ms | Candidate stdout median (range) ms | Prior file median (range) ms | Candidate file median (range) ms |
| --- | ---: | ---: | ---: | ---: |
| Public elapsed | 905 (711–1,373) | 1,020 (663–1,541) | 946 (763–1,459) | 1,251 (785–2,164) |
| Aggregate capture | 164.6 (123.9–245.9) | 217.1 (127.2–330.0) | 153.2 (118.8–271.7) | 157.1 (124.9–350.0) |
| Implementation capture | 603.6 (477.3–797.2) | 623.5 (424.0–874.5) | 606.4 (453.2–917.0) | 818.9 (446.9–1,592.3) |
| Generation read | 59.6 (41.9–280.8) | 60.4 (40.9–80.4) | 64.4 (46.2–146.6) | 86.9 (40.6–239.3) |

The candidate medians were higher in this small, contended debug fixture. The command ranges overlap and the largest movement was in non-Store source verification, so this run establishes public parity and does not establish a command-level speedup. The isolated leaf result measures the improvement attributable to the new descriptor operation. The real test waited through a normal capacity rebooking before it finished. It did not activate an installation or run Windows or Linux executables.

[Frozen candidate](🗑️generated/routes/graph-owned-frozen.json) · [Paired timings](🗑️generated/routes/owned-current-graph-paired-summary.json) · [Public results](🗑️generated/physical-graph-owned-current-graph-public-paired.log)
