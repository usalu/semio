# XLSX Verification Latency Addendum

## Recommendation

Use the existing managed Cargo ingress to run the smallest owning XLSX crate and named law during each local edit, with the shared prototype store. For the existing A1 parser, the concrete command is:

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-stdio-xlsx-base-inferences --lib byte_grants_preserve_bounds_and_reject_invalid_ranges
```

The inference crate declares the live `ArrayRangeCursor` test, and its manifest depends on the base model and schema crates without requiring the top-level XLSX editor test package. For edits to other domains, select the corresponding package and registered target from `xlsx-native-verification-selection.md`; do not run the same formula/array source once through both Base and root XLSX registrations. Follow with the appropriate full, current-source crate and mounted/profile/independent-reader checks for acceptance. This is one staged testing policy using existing `repo cargo`, rather than a new custom runner or a bypass of repository admission.

## Evidence and limits

At 16:36:51 on 2026-12-02, `repo fleet status` reported 13,791 MB real usage against 10,204 MB admitted, 6,407 MB swap and one capacity waiter; its detailed readers were partly unavailable. `repo leases status` showed zero lease waiters and negative capacity headroom. The active `xlsx-office-durable-receipt-dec02.log` recorded 279 compiled units and 25 reused at 60.7 minutes, with a needed 764 MB unit held behind the host warden; these are observations of that particular run, not a prediction for every test. `xlsx-mounted-base-smoke-dec02.log` and `xlsx-mounted-base-smoke-consolidated-dec02.log` each reached source admission around unit 626 of 701 before failing the then-current 33-versus-32-file Base crate boundary, and also reported 47 and 28 changed source observations respectively. Both failures describe their captured snapshots, not the current tree. The active fresh Base log had not finished at its last 2,701-second observation. None establishes a current passing mounted test.

The focused target's crate scope and registered inline test are verified in the live inference manifest and `📐️range/🦀️.rs`; the managed command has **not** been run or timed in this audit. Narrow Cargo selection can reduce compiler/test closure and avoid duplicated suites, but the repository ingress can still enumerate or snapshot a much wider workspace, and cold-cache or capacity waits may dominate. No speedup is claimed until paired managed runs on the same captured generation and cache state measure planning, admission, compile, test and source-drift separately. The existing ticket-local standalone harness passed in isolation, but its timing and mocked dependencies are not evidence of equivalent full-crate or mounted coverage. No product file or running job was changed or restarted.
