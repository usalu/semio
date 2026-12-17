# Installed Repo startup measurement

The versioned [native startup observation schema](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process/⏱️startup/🔣️.json) covers sequential repeated launches of the stable dispatcher for `--help` and `--version`. The Rust sampler uses only the standard library. Elapsed time runs from just before spawn to observed exit with profile instrumentation disabled and output sent to the null sink. Sampling excludes one successful warmup for each route. An unsuccessful warmup prevents a distribution, and unsuccessful samples cannot qualify. Each sample has a timeout and the probe bounds total requested timeout time.

The [installed probe driver](installed-startup-native.py) checked stable launcher, active pointer, dispatcher receipt and generation frontend identities before and after the benchmark. In Repo run `20261217T021852369Z-25942-bn2s4j` both commands completed in all 20 samples on macOS arm64 with generation `66d9093464359da5ec3db5523cd496eab2aac3a1ed7e33bb596c615c0defb884`.

| Public command | p50 | p95 |
| --- | ---: | ---: |
| `repo --help` | 7.752 ms | 8.501 ms |
| `repo --version` | 8.666 ms | 9.220 ms |

The same managed invocation passed the Rust test and independent SQLite derivation of all five rank vectors, plus real subprocess checks for a nonzero warmup and a killed timeout. This baseline describes the existing installed generation under local admission. It is a repeated-spawn result, with ordinary OS caching and host load. It does not qualify a new release, cold-machine performance, interactive terminal rendering, or other platforms.

The [installed public qualifier](installed-public-qualification.py) can apply an explicit p95 budget using `--startup-probe=<absolute path>` and `--startup-p95-us=<positive budget>`. It samples after its existing suite pool and validates the reports before checking that installed provenance stayed unchanged. Budget choices are explicit, and the historical generation's timings alone do not set a release-wide threshold. [Timing design and cold-start scope](installed-startup-gate-design.md)

The budget predicate accepted the exact limit and rejected an exceeded limit, malformed report, forged percentile, timed-out sample, missing sample and nonnumeric timing in `20261217T022015797Z-27522-4zutwx`. Ajv accepted the actual installed report and rejected four malformed reports in `20261217T022030734Z-27719-p0lu81`. The driver can run the existing installed public qualifier after building the sampler by adding `--installed --qualify-p95-us=<positive budget>`.

The full installed qualifier exercised the timing gate in `20261217T022149961Z-28879-qkhods` with an experimental 15,000 µs p95 budget. All 40 timed subprocesses exited successfully. The post-suite p95 was 15.138 ms for help and 17.497 ms for version, so the gate correctly refused qualification. The earlier baseline and this post-suite window are distinct. A separate live build-plan smoke failed before invocation because its graph generation `current.json` was absent. The other six installed suites passed. No release timing threshold was adopted from these measurements.
