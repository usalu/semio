# Compact release metadata during upgrade — 01:49 UTC

`site/upgrade.mjs` now reads the candidate's logical `release.json` through the already receipt-pinned union server after switching when `SEMIO_CANDIDATE_RECEIPT_SHA256` is present. `upgrade-release.mjs` requires a full candidate pin, a successful no-cache identity response, a strong 64-hex content ETag, a bounded body whose SHA-256 matches that ETag, and the existing strict immutable release schema. The ETag derives from the union server's candidate entry opened against the verified native receipt; this relies on its held candidate custody throughout the run. There is no physical fallback for compact mode. Without a pin, the pre-existing physical candidate read remains unchanged. Prior cohort selection, worker cache/range, retained bytes, document identity and continuity checks are untouched.

Test-first missing-helper failure `20261230T014739622Z-80922-t8oo99`; final compact-host + upgrade-release suite passed 6 tests/42 assertions `20261230T014902960Z-90192-tedp13`. It exercises a real sealed compact host, both committed/current pinned old-cohort union servers after a real symlink switch, exact logical release and old asset range, physical legacy read, malformed/invalid/absent/stale response and cache policy. The existing physical union/warm-cache fixture also passed `20261230T014910242Z-91021-nf68nu`. No browser was launched; full real-candidate upgrade remains to be demonstrated.

- `site/upgrade.mjs`: `86c5d01235a26b5a02e9d5e5989431de6b6db890f0f99821cfab179d77fbb1a7`
- `site/upgrade-release.mjs`: `40dab60444becedd5e99fa5b367b5f938ed2e41f479a121c08d1d8f265cb5c2e`
- `site/upgrade-release.test.ts`: `12f9f4dea0299cb4803cabee1b550513b5f36c0255f5fbef0e19fc971a198d3d`

No product source, stage, running queue, browser, Pages or build changed.
