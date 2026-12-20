# Live Catalog Receipt Observation

The current stock catalog receipt is stale according to the existing production verifier. Its generator digest and published output digest both match. Replaying all 35,576 recorded observations found exactly one mismatch: the raw directory listing of `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪪️retained`.

The receipt was last written at 06:44:44 and that directory changed at 06:52:08 on the local host. Its current entries are `🧪️tests`, `🦀️.rs`, and `📦️packages`. Removing any one current entry from the computed listing did not reproduce the old digest, so this evidence does not establish which entry was changed or removed. The verifier intentionally records raw names and node types; no filter or freshness check was bypassed. Genuine regeneration remains necessary.

The read-only diagnostic script lives under `🗑️generated/catalog-receipt-diagnose.ts`; it calls the production generator, output and observation verifiers. No production files were changed for this investigation and no replay was started.
