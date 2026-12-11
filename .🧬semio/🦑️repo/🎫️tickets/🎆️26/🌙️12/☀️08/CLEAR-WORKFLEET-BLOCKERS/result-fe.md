# Lane FE: bound FSEvents and Spotlight load of cache images

## State found

The TS image birth already seeds both markers (`createNativeImageVolumeSilenceSeedV1`, `hdiutil create -srcfolder`) and `applyNativeImageVolumeSilenceV1` runs at attach/open of the cleanup and publication paths. The gaps were the other attach paths, the Rust twin, the snapshot capture volume, the doctor and nested watcher exclusions. All 15 mounted images under `.cache` (8 `.cache/b/*/m`, 4 nested `native/m`, 3 under `test-sandbox`) and the 3 under `~/.l-H403/o/3f08/H481a/.cache` already carry both markers; `🧰️scripts/fe/apply-markers.mjs` ran the new ensure over all of them (`created: []`, `present: both`).

## Changes (marker list is declared once per runtime, equality tested)

1. Markers at every attach (TS/Rust parity, schema-declared):
   - `🍎️image/🤫️silence/🧬️schema/🔣️.json`: `Protocol.markers` = `[".fseventsd/no_log", ".metadata_never_index"]`.
   - TS `ensureNativeImageVolumeMarkersV1` (silence module): idempotent, never follows links, never creates the root, returns created/present/failed by code instead of throwing. `attachNativeImageV1` calls it after every success (also for an attach that finished late); injectable `ports.markers`.
   - Rust `ensure_markers` in the attach crate reads the same silence schema (`include_str!`); `attach()` calls it after every success, so growth and doctor attaches are covered.
   - `🖼️fixed-images/🟨️.mjs` (`.cache/b/<id>/fixed.dmg` login attach, standalone because it is staged into boxes): `ensureFixedImageMarkersV1` with its own schema `Policy.markers` (+ modes); called for every image that is mounted after an attach and for every already-present one. A test asserts its list equals the silence schema list.
2. Snapshot capture: `captureCheckoutSnapshotV1` now calls `silenceSnapshotVolumeV1` (new, exported with a ports parameter), which uses the existing but previously unwired `ensureHotVolumeSilenceV1`: a base on a mount of its own gets the markers once per process, the system data volume is never written, an abort is never swallowed. The overlay volume already marked itself at creation.
3. Doctor (`🩺️doctor`): new rule `host.event-daemon-heavy` (warn at `rssWarnMegabytes` 2048 or `cpuWarnPercent` 90, error at `rssErrorMegabytes` 8192; fix kind `ask`, command `sudo killall <daemon>` named in en and de, never run by the doctor). Policy `eventDaemons` (programs fseventsd, mds, mds_stores), schema (`EventDaemonFacts`, policy, facts), TS types, Rust analysis, new probe module `🔎️probes/🔔️event-daemons` fed from the existing process table inside the host probe, README en/de.
4. Replica watcher: the layout excluded only top-level names, so a nested `🗑️generated` of every ticket and nested `node_modules`/`target`/`.nx`/`.cache`/`dist` were still delivered to the daemon (a recursive FSEvents stream cannot exclude them, and its exclusion list is capped at 8). Added `nested` to the watch policy classes (`ticket-generated`, `build-cache`, consumer `replica` only), `nestedNamesV1`/`nested_names`, `Layout.nested`, and `watchLayoutAcceptsV1`/`Layout::accepts` drop any path with a nested component (FE0F-insensitive). Cache image mount points live under the already excluded top-level `.cache`.

## Tests

- TS silence: ensure creates, is idempotent, an independent Python reader sees the same tree; link / missing root / foreign entry reported by code (silence 10 pass, attach 14 pass incl. the new marker test).
- TS fixed images (10 pass): ports test (attached and present both marked), temp-dir stand-in with Python oracle, list equality with the silence schema. Existing tests got a no-op `markers` port.
- TS snapshot silence (`checkout-snapshot/🧪️tests/silence.test.ts`, 3 pass) and hot-volume (5 pass).
- Rust attach crate: 6 pass (3 new: ensure, ENOENT/EEXIST by code, attach success marks and failure does not).
- Rust watch-policy: 14 pass (new nested test; shared vectors `🌳️roots/🧪️tests/🧫️fixtures` gained a nested row, TS, Rust and the independent Python oracle replay it).
- Doctor vectors: 12 stated cases for thresholds in `🔎️probes/🔔️event-daemons/🧪️tests/🔣️.json`, Rust test plus independent Python model (`python3 -I 🐍️.py 🔣️.json ../🔣️policy.json`: 12 checked, 0 mismatches); two new fixture and oracle cases in the doctor fixtures.

## Findings on this host

- `fseventsd` (pid 92133) holds 5678 MB RSS at 102 % CPU after 2 days; the new doctor check reports it as a warning. A plain `fs.watch` recursive watch in a temp dir delivers 0 events right now, which is why the two real-event tests of `🌳️roots/🧪️tests/🟦️.ts` fail here (8 pass, 2 fail, unrelated to the layout change). Restarting it needs root: `sudo killall fseventsd`.
- `🧪️tests/🧫️fixtures/🔣️.json` of the doctor was re-serialised (indent 1) when two cases were added, so its diff is noisy; data of the existing 70 cases is unchanged.

## Not done / status

- Rust compiled and green: attach crate (6), watch-policy (14), doctor core (8 incl. the oracle over 72 cases and the catalogue check).
- NOT compiled: the doctor probe in the repo-cli crate (`🔎️probes/🔔️event-daemons`, its Rust test and the one-line host-probe wiring in `🔎️probes/🦀️.rs`). `repo cargo ... -p semio-framework-repo-cli event_daemons` is refused with exit 75 by the disk gate (host cache volume 5.4 GiB free, gate 8.0 GiB, reclaim freed 11 MiB); that is lane DF territory. Re-run after space is freed: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cli event_daemons`. The probe's pure logic is independently checked by the Python model (12 vectors, 0 mismatches) and the rule/analysis path by the doctor oracle.
- NOT promoted: `SEMIO_REPO_SEAL=promote repo capacity run --memory=3072 -- repo fleet status` waited 1200 s and then 580 s in the capacity queue (need 3072 MB, host short by 6-9 GB, load 40-49, fseventsd at 5.7 GB) and was cut off; it never got a slot. The earlier `repo test-file` runs promoted the live tree at their time (sealed snapshot 4458970cb374 and 92a295488358), so edits made after them (fixed-images, watch-policy nested, snapshot silence, doctor) ran in per-run sealed snapshots only. Re-run the promote command once the queue drains.
- Real-event tests of `🌳️roots/🧪️tests/🟦️.ts` (2 of 10) fail on this host because FSEvents delivers nothing at the moment (see above); restart `fseventsd` (root) and re-run.

## Verified 12/10 (lane VP)
- NOT verified: `-p semio-framework-repo-cli event_daemons`. Two runs reached the compiler. The first failed in the `semio-framework-repo-mcp` build script: "catalogue rows neither exposed nor excluded: serve start, serve wait, serve status, serve list, serve logs, serve stop" (lane RD's new `repo serve` verbs). I added six `serve` rows to `excluded` in `🔌️mcp/🖼️assets/🏗️build-surface.json` (before the 05:00 freeze; long-running supervised servers stay with the main session; JSON valid). The re-run was then refused by the install contract mismatch, and the edit freeze ended further retries. Re-run after INSTALL LANDED.

### Update 12/10 after INSTALL LANDED 05:57 (lane VP)
`repo cargo ... -- test -p semio-framework-repo-cli event_daemons` exit 0: both probe tests pass (`every_vector_yields_the_stated_facts_and_findings`, `the_finding_names_the_restart_in_both_languages_and_the_doctor_never_runs_it`). The first attempt after the install failed on `machine_state::identity` (a peer's edit in flight); it compiled on retry. Promote and the two real-event tests of `🌳️roots` were not re-run.
