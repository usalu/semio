# Dashboard Readiness During Interrupted Publications

In the recorded installed A/B, workers, rates and backlog failed in each of 12 reports. Memory failed in 11. Those reports establish a recurring visibility problem under mounted-store contention. They do not identify a corrupt readiness file as the cause of those production timeouts. The targeted dashboard fixture reproduces a separate, actionable loss of worker visibility during a short publication interruption.

A present but torn `ready.json` could previously make a worker look missing in an otherwise `available` dashboard frame. The daemon could then persist that frame as its last complete view. The Rust reader now checks the witnessed presence of readiness against the parsed record before allowing a full observation. Failed physical witnesses also prevent publication of a complete view. Successfully observed readiness from other origins can still reach a cold overview as a readiness-only partial frame. A missing optional publication remains distinct from a present publication the reader could not establish.

An active dashboard with a recent complete frame for the same store and view continues displaying that frame with its original observation time and localized last-observation banner. A failed view does not update the saved timestamp. Normal store refresh resumes automatically after valid readiness returns. The existing per-source deadline, original 30-second replay expiry, and request scope checks still apply. The shared store remains read-only.

The focused Rust assertion failed on the previous reader, which returned `available` for a torn readiness record. The restored sequence also covers a worker without a readiness publication and an unaffected peer during interruption. The dashboard fleet suite passed 24 cases with two external-fixture cases skipped. Independent Ajv and TypeScript checks passed eight tests with 481 assertions, including refusal to store a partial or replay as a fresh observation.

Eight native daemon tests passed. The wire fixture retained the original `atMs` and unchanged saved payload through an interruption while connected, and it still recovered after a daemon restart with the entire store unavailable. The new PTY journey against the previous standalone executable failed at the expected screen transition. It displayed the interrupted worker as currently missing and `1/2 ready` without an age banner.

The dashboard fleet leaf also passed the Windows GNU cross-check. The installed public measurements were reused for this diagnosis. This change improves how the human dashboard represents lost readiness and does not change how many sources the public fleet command completes.

## macOS PTY

The bilingual journey passed with the real terminal executable and a freshly linked daemon running the updated fleet reader over the normal socket. The terminal SHA-256 was `37089440560a29bdc796efccad83f1696c878d4c1f1514f25e7a04097e5ab37a` and the test daemon SHA-256 was `6398fe037cfba4e4f827b199ed966ade1799f903a48df0f5b5903fb61eb8659d`. The journey explicitly tolerated the expected build-skew notice for this split run and exercised the normal keyboard shortcut, detail view, age banners, store loss and recovery. No `repo dashboard` command ran.

The saved observation appeared 1.011 s after the readiness record was torn in English and 1.013 s in German. The same view showed the restored live record 2.039 s and 2.035 s after the interruption began. Reopening while the whole store was unavailable painted the last observation in 126 ms and 123 ms, respectively.

After the host admitted the standalone build, the same journey passed in 8.10 s with a single executable at SHA-256 `4343366a566a67d203353719cb31a7f4047247392c44aedd50ef738b4c76349d`. The saved view appeared after 985 ms in English and 997 ms in German. The live record returned after 1.986 and 2.003 s. Reopening during whole-store loss showed the saved view in 131 and 133 ms. The combined run used the default same-build keyboard assertions.

## Dashboard ring reads

Some publishers omit optional metrics from their rings. The dashboard previously read the first ring header to discover absent metric IDs, then rediscovered all tiers and reopened the same header to fetch the published subset. The Rust ring reader now projects the available IDs after its first discovery. It preserves requested order, duplicates and exact series values. The strict reader still rejects unknown IDs, including for the fleet rate calculations. The native open counter checked the three-tier golden. The former strict retry sequence opened four rings, with tier zero opened twice. The new projection opened each of the three rings once and returned identical points.

The neutral selection fixture covers a mix of present, absent and repeated metrics, all-missing metrics, and an ordinary selection. Independent TypeScript and Python ring coverage and the dashboard Ajv checks passed 23 tests and 1,887 assertions. The native metrics and dashboard suites also passed with their existing chart goldens. These checks quantify removed file work on a fixed fixture. They make no claim about mounted full-report wall time.
