# Standards Example and Archive Audit

This is a static census of the current Play route catalog and staged browser descriptors, not a live 15-route success. Only Eurocode and Structural have an active model-head pair; the Base, Energy and Materials flat directories are stale/unpaired and cannot establish current publication. Every listed row has nonempty inline DSL and English and German native labels in its staged descriptor. The counts and first alternate refer to descriptor order, not a claim of current runtime availability.

| Route | Configured initial ID (English label) | First different ID (English label) | Staged count |
| --- | --- | --- | ---: |
| din4108 | demo (Compliant ETICS dwelling) | failing-thin-insulation (Failing thin insulation) | 2 |
| din16798 | compliant-office (Compliant office) | noncompliant-office (Non-compliant office) | 3 |
| din18599 | demo (Demo) | compliant-detached (Compliant Detached House) | 5 |
| en1990 | high-consequence-office (High Consequence Office) | road-bridge-compliant (Rail Bridge Compliant) | 9 |
| en1991 | de-office-compliant (DE Office Compliant) | multi-fail-noncompliant (Multi-Fail Noncompliant) | 10 |
| en1992 | compliant-office-frame (Compliant Office Frame) | failing-under-reinforced (Failing Under-Reinforced) | 9 |
| en1993 | heb240-compliant (HEB 240 Compliant Frame) | high-strength-connection (Overloaded Steel Frame) | 4 |
| en1994 | composite-floor-beam (Composite Floor Beam) | composite-floor-beam-failing (Failing Composite Floor Beam) | 5 |
| en1995 | glulam-floor-beam (Compliant Glulam Floor Beam) | glulam-footbridge (Compliant Glulam Footbridge) | 6 |
| en1996 | loadbearing-wall (Load-bearing Clay Wall) | multi-fail-masonry (Multi-fail Masonry Wall) | 5 |
| en1997 | demo (Compliant geotechnical package) | compliant (Compliant project) | 6 |
| en1998 | seismic-rc-frame (Seismic RC frame (DE S_aP,R 1.5 m/s², compliant)) | seismic-rc-frame-fail (Seismic RC frame (DE S_aP,R 1.5 m/s², failing)) | 7 |
| en1999 | aluminium-roof-purlin (Aluminium roof purlin) | noncompliant-multi-fail (Non-compliant aluminium beam) | 4 |
| iso16757 | demo (Conforming catalogue) | broken (Broken catalogue) | 2 |
| vdi3805 | demo (Demo) | nonconforming (Nonconforming Valve Dataset) | 23 |

The strict ticket route probe requires `PLAY_TEST_PICKER_ROUNDTRIP=1` and `PLAY_TEST_OBSERVE_ARCHIVES=1`: it selects the first enabled named distinct option, checks its selected ID, restores the initial ID, and waits for archive-transfer completion counts 1, 2 and 3. `PLAY_TEST_REQUIRE_DRAW=1` additionally requires new drawn geometry. Archive observation instruments the source `🧾️app-channel/🧳️archive-transfer/🟦️.ts` call to `drive`, counts completed calls and refuses if that exact site is unavailable. A counter is a transfer acknowledgement; this census does not establish that any given UI interaction delivered the correct payload.

The seven-route `verified-5fdb5adc-routes.jsonl` records no picker result and empty archive counters: it did not run these witnesses. The official Playwright suite independently exercises curated example and role round trips with paint and zero console errors; it does not use these `PLAY_TEST_*` probe flags. No low-complexity user-facing defect was established by the census, so no plugin asset was changed. Rebuild and pair the other three models, then run strict probes on all 15 and inspect initial and alternate acknowledgements and failures before asserting live coverage.
