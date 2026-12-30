# Detached session progress companion

The detached `session-progress-companion.ts` constructs a workspace companion for two existing root laws: input identity progress and funded child loans. The first uses a feature-gated opaque owner probe around the actual progress cursor and retirement helper; the second retains the existing loan and receipt assertions. Neither exposes mutable access to a live job. The existing variation and queue laws are also moved unchanged to a named integration target. The original source fixtures remain at their owned paths.

The in-memory overlay passed Rust syntax and source-reader checks in run `20261230T082627198Z-82745-onzp5b`. Its review patch is `🗑️generated/session-progress-companion.patch`, SHA-256 `2931cb650a1bc9abb031b842b2c0647f28cd2c9a3e55927a6c1697f84cdb1911`. The parent workspace test namespace fix is included in the live preimage. This patch is a candidate, not a mounted change.

| Source closure | Bytes | Active lines | Result |
| --- | ---: | ---: | --- |
| Session production | 250,831 | 3,621 | Within policy |
| Session with testkit feature | 250,831 | 3,636 | Within policy |
| Session root unit tests | 313,701 | 4,515 | Over 262,144 bytes and 4,000 lines |
| Variation and queue target | 9,764 | 226 | Within policy |
| Progress companion | 6,438 | 78 | Within policy |

The root inventory is 25 original tests: 23 retained and two moved. Six separate variation and queue tests remain intact. More owner-specific splits are necessary; deleting or disabling tests is not a solution. The root closure remains 51,557 bytes and 515 lines over the limits.

Independent neutral checks use the existing progress fixture with Ajv and SQLite (`session-progress-oracle.ts`, eight cases, run `20261230T082353984Z-49886-ywvp0s`) and the existing source-loan fixture (`session-loan-oracle.ts`, three cases, run `20261230T082738917Z-11877-wvoha9`). These validate progress counters and loan arithmetic, respectively; they do not substitute for native execution.

The workspace lock lacks the new companion package, and the current Repo patch reader rejects new-file `/dev/null` sections. A supported stage containing the new files, workspace registration, and synchronized lock is required before native validation. No Cargo build was started. Once supported, run the companion's `--lib` test and the session `variation-queue-laws` integration target through the managed Repo stage, then separately resolve and verify the remaining root test closure. Rust type checking, funding behavior in native execution, and complete workspace admission remain unverified.
