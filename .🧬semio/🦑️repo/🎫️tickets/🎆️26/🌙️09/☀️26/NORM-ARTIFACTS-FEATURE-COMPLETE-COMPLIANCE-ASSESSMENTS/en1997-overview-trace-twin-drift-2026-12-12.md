# EN 1997 overview trace twin drift — 12 December 2026

The authored `🧭️spec-trace/🔣️.json` row `GEO-F01` includes both `en1997.6.5.bearing.` and `en1997.6.5.4.eccentricity.`, and its bilingual description mentions the precaution trigger. The generated Rust twin `🧭️spec-trace/🦀️.rs` still has only the bearing prefix and the older description. The EN 1997 catalogue panel imports the Rust `TABLE`, so the new project check `en1997.6.5.4.eccentricity.precaution.{footing}.{loadCase}` is not matched into this overview row despite matching the authored prefix. The shared matching function accepts nonempty contained fragments.

The first row of section `shallow-foundations` is GEO-F01. The maintained bilingual browser overview derives its expected label from JSON and selects `norm-catalogue.table-spec-trace-shallow-foundations.GEO-F01`; its description assertion will expose the stale Rust twin when the served component reflects this tree. Regenerate the twin through its owner and verify it against the JSON before relying on hosted navigation. This inspection performed no generator, host, browser, build or source change.

## GEO-F04 reconvergence on 13 December

The all-family trace verifier found a single mismatch in GEO-F04. Live native project source estimates drained base sliding conditionally, omits passive resistance and records the active earth action basis for embedded footings. The generated Rust table already described these facts. The authored JSON had reverted to earlier passive-resistance wording that matched neither the project check nor the entity-bound catalogue reference path.

Managed run `20261213T013908858Z-77819-prs8b2` restored the English and German wording from the live generated table into the authored GEO-F04 row. Both preimages were archived and reread with SHA-256 `eb3c24f7e826c0b1f4817d820fafda8c47bb3db854ff9ed9d4283e5d885b4f44`. The generated table was held byte-for-byte, and rendering the complete authored table yielded that same table. Stock verification `20261213T013918918Z-78612-yv6hm8` passed all 15 families after reconciliation.
