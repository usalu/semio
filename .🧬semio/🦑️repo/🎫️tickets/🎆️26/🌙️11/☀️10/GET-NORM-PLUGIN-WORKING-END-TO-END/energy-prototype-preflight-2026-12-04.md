# Energy and prototype preflight

The active lean coordinator is running norm, norm-eurocode and norm-eurocode-materials as one release/browser pass against managed .cache/s/7474e93ae456; its CLI explicitly requests 25,769,803,776 bytes minimum lane free. The managed snapshot metadata declares full digest 7474e93ae456af679b6c5602d1c0d50ce22808b3c2e2d1ecc5133840b46da215. At inspection it had not yet logged lane admission or a generation; do not treat its requested minimum as actual admitted space. Host and Rust home each reported 34,420 MiB free, but that does not measure whichever lane shard the pool later selects and may change.

The scheduler status showed two active jobs from the same agent: preview 768 MiB and cohort 4096 MiB, filling maxPerAgent=2. A separate Energy or prototype command now would queue regardless of the capacity status 2,874 MiB spare; retain current two jobs and start the next build only after the cohort genuinely settles and releases its scheduler slot. Normal image, per-writer disk and physical-link gates still apply.

Keep Energy as its own release/browser pass on the same held 7474 snapshot: combining it with the lean group selects a different thin-LTO profile and may force a much more expensive final link. Historical Energy storage and memory events are not current forecasts. An explicit --minimum-lane-free is a minimum, not a bypass; use a currently justified value and respond to the measured admission quote, rather than automatically applying the 24 GiB group minimum or declaring it sufficient. With the existing pool, same workspace/crate/flavour affinity and local cache can reduce work but a hit is not assured.

Prototype is a distinct profile and model publication, so release artifacts alone do not satisfy prototype verification. Historical grouped five-component prototype admission requested 30 GiB and was refused; the earlier plan proposes serial individual passes with 8 GiB initial minimum as a historical starting point, not a measured guarantee. Check real current quote and lane device for each pass; avoid a five-component cold group without a current safe forecast. A lower-risk time optimization is first verify which exact prototype source/receipt pairs already match the 7474 cut under the existing strict verifier, then rebuild only components that genuinely fail that check if the final requested gate permits per-component reuse. Shared SDK change may invalidate all five; assume no reuse until proved. Publication receipt sourceTreeDigest identifies the selected source closure, not the snapshot digest itself, so validate the actual receipt, source roster and bytes against the exact cut with the owner verifier rather than equating those hashes.

No Cargo, browser, scheduler mutation, or publication was started during this preflight.

A direct read of the five prototype model heads used the production source-verdict reader against the managed `7474e93ae456` checkout. It returned `unattested` for Norm, Energy, Eurocode, Materials, and Structural. The existing model heads cannot satisfy the same-source comparison. The acceptance pipeline still needs five actual prototype model publications.

The general fleet advertises smaller slots, while the exact linked placement still has zero slots at 6,110 MiB. `SEMIO_OFFLOAD=distribute` can offer eligible non-final work but disables this path's serial per-unit growth policy, which is available under `never` and `finals`. A full-pass reservation would need its own successful admission. The two exact remote-only native files were refused. The active same-source cohort stays on its admitted local route.

The active cohort owner is the `codex-dec4-structural-authority-joint` coordinator, PID 99753 at this checkpoint, with downstream logs under `codex-dec4-norm-authority-cohort-*`. It reuses managed checkout `7474e93ae456` for Lean, Energy, the 15-route release replay, and the five prototype models and descriptor comparisons. The preview owner is PID 99309; its port 6033 document and exact core were verified after promotion. The Lean stage reached 1,353 broker unit records without staging an artifact at 58.1 minutes.

At 08:20 CET the Lean publication exited 0 and the coordinator started Energy. The production source reader matched all four other release heads to `7474e93ae456`. The older Energy head was stale, as expected until its active release publishes.

Energy `wn3JbnM` on pooled lane `pa3187d` reached 780 broker unit records. Parent grant growth eventually reached 6,732 MiB. Its new wait is the exact strict physical gate requiring 6,144 MiB plus 2,458 MiB margin. Raw samples were roughly 5,300 MiB. The existing broker has bounded retry handling. The lane hold applies only when its narrow physical-refusal predicate is met; ordinary cancellation and parent-memory failure do not establish preservation.

The acceptance runner now supports a separately authenticated prototype-model phase if the Energy release terminates at the physical gate. It can reuse the completed Lean phase and the prototype phase when both coordinator logs attest the exact same checkout. The final descriptor comparison still rechecks the actual prototype and release receipts. Three process-stub controls passed for prototype-only scheduling, same-source resume, and cross-cut refusal. The active Energy and preview jobs were left in place during this preparation.

## Prototype browser fallback

The cohort runner can build the five components with the prototype browser facet and then open the full suite against the exact Structural source cut. The browser facet also publishes the same-source model receipts needed for the eventual release comparison. Its full Play phase checks all 15 routes and the EN 1992 remedy. A dedicated browser verdict is written only after that phase passes. The previously available prototype-model-only mode remains usable for a comparison pass.

Three mocked launch controls passed. They exercised browser dispatch with all 15 distinct routes and the exact source, refusal after a failed component pass, and the isolated model pass. These controls establish invocation behavior. They contain no actual prototype artifact or browser verdict.

## Link forecast and history

The previous passing Energy release from cut `d2a0f9494957` reported a 3,956 MiB forecast before eventually publishing. The older cut is absent from the local snapshot store, and the log’s forecast does not measure final RSS. The current component admission ledger contains four successful Wasip2 finals with the exact `release+lto-off+cgu-16` profile and no matching thin-LTO rows. The authored release policy explicitly gives Norm Energy the thin profile and the four other Norm components the lean profile.

The broker uses matching measurements with 15% headroom if available. An unmatched component final falls back to 6,144 MiB for thin LTO or 3,072 MiB for lean. The physical gate additionally holds a 15% host margin. Component runs read their measurement ledger at startup. The broker records new measurements from successful noncached units, but no supported manual history import was identified. The prototype pass publishes a separate profile and cannot supply thin-LTO release measurements.

## Release timeout and retained compiler lane

Run `wn3JbnM` refused the Energy final after 2,703 seconds in the broker queue. Its final report measured 2,601 MiB above the physical reserve against a 6,144 MiB estimate. Cargo exited 101 and the release stage exited 1, with no linked Energy artifact. The native lane reader confirmed that `pa3187d` acquired a restart hold, with 1,707 seconds remaining at the first successful post-timeout read. This preserves current fingerprints for a bounded warm retry if physical or fleet admission changes. It does not reserve a remote worker or grant physical headroom.

The independent same-source prototype browser coordinator started immediately. It initially waited for its 4,096 MiB local grant behind a graph plan. The active 6033 preview continued to serve the verified Structural release digest.

After the graph plan released capacity, the prototype received its 4,096 MiB reservation. The capacity summary reported 9,134 MiB available at admission, while a later direct sample of the strict broker’s host memory reader returned 6,250 MiB. A fresh signed link query still returned zero slots at both 6,144 and 8,192 MiB. No admissible Energy retry opened during the hold. A later exact lane lookup after the hold returned no record for `pa3187d`. A retry can still check its unit cache, but it can no longer count on that lane’s warm Cargo fingerprints.

## Full Play evidence files

The outer full replay and its browser delivery subprocess initially used the same log stem. The subprocess opened the file in truncate mode while the parent retained its file descriptor. Full cohort delivery JSON now has a dedicated `-full-play-delivery.log`. The outer `-full-play.log` retains the phase verdict, and named route, pane, joint and server evidence keep their prior paths. The promotion evidence self-test passed with distinct records and detects missing delivery evidence. The two verified scoped runs used separate coordinators and retain their original evidence.
