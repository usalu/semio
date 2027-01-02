# Portable station scanner mount

The previously detached scanner is now included by weather/portable.rs and re-exported as simulation-session::StationScan. Its public surface is admit, progress, step, work_demands, close_demands and close_step. Direct unfunded construction remains private. The scanner owns its boxed frame and in-progress location string; the outer retained command owns and validates the snapshot source and settles the published WeatherSummary and its string. No command currently invokes the scanner in this change.

Rust grammar passed for the session root, portable owner, scanner and scanner tests in 20270101T082221056Z-98096-fthnwf. Python CSV independently checked the existing annual fixture (20270101T081509817Z-58531-iqwa76). The mounted native tests project annual CSV/summary parity, cancellation after 64 turns, 3000-byte UTF-8 name with 1024-byte copy grants, and explicit string/frame retirement. They were not compiled or executed: the native capacity gate remains held. The interactive lane source declares 2,000,000 fuel (20270101T082153768Z-95771-ctl7at), but actual lifecycle and low-grant behavior must be confirmed by native tests. Source paths and lengths were checked (20270101T082242550Z-189-q2ctir).

The command bridge must validate ArtifactCommandInputs.snapshot_read each turn, publish only under the revision/generation fence, separately retire result ownership on all paths, and handle work_demands None as a pending paid source lookup. The UI remains on the original resolver path until that bridge lands and is verified.

- 🦀️.rs: 5ccd307d948b15e66f94e95af7f2c0f825636638e2bd5fed448664ffb5c113c9
- 🌦️weather/🌧️portable.rs: 4e0c950921674f27e92d9ed73f6edf623bf805cfa5838cfdeda798ba2d708c42
- 🌦️weather/🌧️station-scan.rs: 241f9626b06dfa4ccb8cc80bd348c992fea99f1ec6bbaf7065372b72f4ee0e22
- 🌦️weather/🌧️station-scan-test.rs: 2b7c6e82e1a4fb017a7ecb24975e5cddc4d691b8df7f9252caca9cab828a9e4c
