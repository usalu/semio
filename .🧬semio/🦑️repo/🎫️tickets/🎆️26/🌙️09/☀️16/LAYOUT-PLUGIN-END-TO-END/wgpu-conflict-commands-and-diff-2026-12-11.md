# WGPU Conflict Commands and Diff Performance

## WGPU conflict commands

The browser renderer never read the guest's roster at session startup and locally removed selected conflicts after accept or discard. The native renderer's older resolve path also accepted any Conflicts frame and substituted an empty roster for a missing reply. The guest implementation sends both read and resolve rosters with the request sequence. A successful resolve also sends a correlated MergeReport.

An ignored eight-file overlay now routes the WGPU browser calls through the retained instance's existing AppChannel. The JavaScript handle forwards the canonical Pack bytes to the Rust bridge so neither side converts wide integers to JavaScript numbers. The Rust shell seeds its roster on both targets and replaces it only on a successful reply. A failed call retains the existing roster and selection. The native exchange selects the same request's reply and rejects missing or duplicate rosters. Both Rust routes use the same Pack roster decoder. Source and candidate hashes were checked in run `20261211T035844007Z-57783-p0btds`.

The browser handle and roster selector ran with the real AppChannel client, byte codec, sequence ledger and existing test handle. The unmodified browser handle failed the six initial cases because the guest command methods were absent. Thirteen combined tests and 84 assertions passed in `20261211T035914203Z-58523-x4hvwc`, including read, accept, discard, refusal, missing and duplicate replies, unsolicited and mismatched frames, and separate instances. The Rust files in this layer remain staged. The fixture does not run the mounted WGPU shell or a real browser guest, and it does not cover roster updates triggered by unsolicited replication or the repaint following an accepted replay.

An independent bounded TypeScript comparison for eight files in the prior React clock and conflict overlay found the same 53 harness diagnostics in baseline and candidate. The unrelated stub imports limit that result. A negative-control timestamp change triggered the expected cross-file type error. The full graph attempt exhausted its 640 MB V8 heap before diagnostics. [Bounded compiler audit](./🗑️generated/semantic-clock-independent-audit.md)

## Diff performance

A 500-line leading insertion made the React renderer allocate 251,502 dynamic-programming cell slots. For that same fixture, the model extracted from the native fallback misclassified the change as 500 removals and 501 additions. The expected result is 500 unchanged lines and one addition. Neutral fixtures and narrow identical-input and unique-leading-insertion fast paths are staged. The React checks passed against the actual code and the independent `diff` library. The direct Rust witness was cancelled during capacity admission and has no execution result. Arbitrary large inputs still need the same deterministic bounded algorithm on both targets. [Diff corpus and evidence](./🗑️generated/line-diff-neutral-audit.md)

## Managed build

The Cargo metadata request completed successfully and identified the standalone test plus exact local path dependencies on the framework kernel and Pack JSON. The managed one-job offline typed invocation test is running as session 97302. The metadata result does not verify the typed parser. At the most recent capacity sample, the host had 4.79 GiB free against the 13.5 GiB hard floor. No extra collection, mount changes, or worktree mutation was performed.

## Coordinator convergence

The g1-m17 worker remained alive with a two-second heartbeat and a recent health sample. Shared-source trust still recorded a failed round and no verification. All 32 protected local files matched the preservation manifest. Shared source and the replica journal were left untouched.
