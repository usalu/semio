# Doctor and fleet status native port: status (NOT finished)

## Done
- `semio-framework-io-ordered-json` (`🧰️framework/🔨️modules/🚪️io/📐️ordered-json`): insertion-ordered JSON value whose pretty/compact writer matches JS `JSON.stringify`; needed because serde_json has no `preserve_order`, so byte-identical `--json` needs ordered output. 3 tests pass.
- Empty crates `semio-framework-repo-doctor` (`…/🏗️build/🩺️doctor/📦️packages/🦀️rust`) and `semio-framework-repo-fleet-status` (`…/🚢️fleet-status/📦️packages/🦀️rust`), registered in `Cargo.toml` and `🧰️framework/Cargo.toml`; they resolve (manifest paths verified by the ordered-json build).
- Build recipe with the coordinator budget: `--memory=2048 --cpu=2 … cargo test -j2 -p <crate>`; a build waited about 3 min in the capacity queue.

## Not done (no TS deleted, no catalogue change, no failing test fixed)
Scope read: doctor TS 1.9k lines (+ rules 64 KB, texts, schema), fleet TS 3k lines (+ 180 KB schema). Measured plan:
1. Doctor pure core in the crate: policy/rules/texts loading from the existing JSON, `analyzeDoctorV1`, `buildDoctorReportV1`, `formatDoctorReportV1`, argument parsing; fixtures generated from the TS as oracle.
2. Doctor probes and repairs as repo-cli modules (`🩺️doctor/⌨️command/🦀️.rs`, `super::` access to `lease_status`, `capacity_observation`, `session`, `tools`, `store_gate`; dependency facts crate exists): bounded parallel runner with the 400 ms store budget and the shared verdict; storage image repair/grow (hdiutil, directory grow) has no Rust equivalent yet and is the largest piece.
3. Fleet aggregation + renderers (95 KB TS) in the crate; readers as repo-cli modules reusing existing native readers (`--read-fleet` sections, rates, broken, health, scheduler, workers, memory).
4. Register `doctor::try_run` and extend `fleet::try_run` as `nativeHandlers` in `🔣️catalog.json`, then delete `🩺️doctor` and `🚢️fleet-status` TS entry points that nothing else imports (many other modules still import the fleet/doctor schema and reader TS; check each before deleting) and the `script.ts` doctor route.
