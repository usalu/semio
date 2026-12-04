# Hub Cargo 256 MB Grant Audit

The existing ticket records three authenticated Cargo cancellations with 256 MB attributed, including PID 1621 at 20:45:34 and 1,070 MB observed (`sourcing-progress-and-build-speed-2026-12-02.md`, lines 1874–1880). Those records do not preserve the live grant rows, stats, claims, or complete process ancestry needed to prove which accounting path produced 256 MB. The current ledger cannot reconstruct those historical rows.

## Attribution code

`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts:480` describes the implementation at lines 482–500: sum live reservations booked at each PID; an unclaimed subject inherits the nearest granted ancestor; a labeled `cargo-growth` grant combines with a valid ancestor parent; a pre-existing claim takes precedence over the ledger. Start-time mismatches are rejected. `applyWardenClaimsV1` at lines 589–596 supplies a fresh explicit claim before ledger attribution.

`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts:54` reads grant rows and merges validated `.stats` for retained reservations before invoking `chargedHostMegabytesV1`. That means 256 is an attributed charge, not necessarily the originally reserved amount. A growth grant must have operation `cargo-growth`, a `unit-growth:` label naming the actual live ancestor grant, and a valid ancestral PID, or it is not combined.

`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:287` implements idle charge; lines 323–361 compute settled and elastic charges and take the minimum. The idle test fixture `.../🌡️host-capacity/🧪️tests/💤️idle-grant/🔣️.json` specifies a 512 MB keep floor (subject to reservation cap), so these fixtures do not establish that 256 is this idle baseline. The applicable actual policy and historical stats are needed to prove any decay mechanism. Retained charges can lag changes until the holder heartbeat; a mismatch in scope or identity between measured holder and cancelled Cargo subject is another possibility, but neither is established by the cancellation records.

## Supported admission

`repo capacity run --memory=<megabytes> --cpu=<cores> -- <command>` is documented and admission respects memory floor, hard pressure and queue. It is not a proven fix: an explicit-memory grant is retained but still subject to the charged/elastic/idle accounting above, and a nearer grant or explicit claim may take precedence. No capacity floor was changed, builds started, production changed, or owner processes disturbed. The unrelated existing ticket stays open.
