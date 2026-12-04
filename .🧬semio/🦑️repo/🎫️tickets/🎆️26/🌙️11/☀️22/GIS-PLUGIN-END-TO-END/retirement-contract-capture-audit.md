# Retirement contract capture audit — 2026-12-04

The sealed Hub log supervisor-1796350460598-36576-hub.log reports E0432 on the reexport in value/♻️retirement/🧬️contract/🦀️.rs:9, saying OriginalRetirementQuoteLoan and OriginalBirthQuote were missing from original_close. The full compiler log cargo-artifacts-nUH4jV.log reports one primary E0432 and no other compiler errors.

Current live source reexports both names at line 9 and defines both as public structs at lines 27 and 30 of ♻️original-close/🦀️.rs; live ticket, decoder and value facade consumers reference them. The file is unconditionally included using the explicit path in the contract root; no feature gate surrounds the definitions. Therefore the exact captured missing-symbol diagnosis is not reproducible from these live bytes by inspection. This does not establish that the current contract compiles, nor does it identify how the captured package got its bytes. File mtimes precede the end of the supervisor log and do not establish the snapshot cut. Confirm the sealed package source and provenance before attributing the discrepancy to peer synchronization, copy closure, or cached material.

No production edit or heavy build performed.
