# Staged production browser matrix

The production Pages publisher passes a single repository-owned verifier to the existing static-site staged gate. It runs the complete bilingual production workbench in Chromium, WebKit and Firefox sequentially against that same staged checkout, followed by the large Checks gate in Chromium. A browser fault terminates the verifier before installation. The existing proof verifier and single-engine production diagnostic remain available. No engine falls back to another engine in the matrix.

The fixed order limits the run to one browser process at a time. Each engine starts a separate managed invocation, with its own clean process and output. The shared large Checks runs once because all three workbench runs already cover saved-document interaction, and the large fixture adds a separate scale and exhaustiveness requirement. This gate establishes managed-engine coverage only; real Safari/iOS, spoken screen-reader output, and a complete actual-device matrix remain separate evidence.

The host contains all three managed executable paths (20261229T215004808Z-64157-pb9st1). The neutral sequence and refusal cases passed two Bun tests and nine assertions (20261229T215130268Z-68053-n4ci7w). An independent SQLite ordering/select model checked the same fixture and verified publisher selection (20261229T215130268Z-68054-wvdmpq). The two entrypoints bundled successfully (20261229T215130258Z-68052-l8v4pd).

A real managed invocation with an absent staged directory started only Chromium, rejected missing index.html and returned exit 1, even with inherited live-proof and Firefox settings (20261229T215146679Z-68857-nf1jd0). No browser launched in that negative probe. Actual success, scheduler elapsed time, and platform-specific availability remain to be verified on a current packed cohort.

The production post-install smoke explicitly runs Chromium in the normal smoke mode. The production matrix itself still runs only on the staged checkout.

The final publisher bundle passed (20261229T215314492Z-72904-njtbva). The combined receipt, offline, report and browser-matrix fixture tests passed 16 tests and 81 assertions (20261229T215314492Z-72903-sw37cp).
