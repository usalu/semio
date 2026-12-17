# Prepared Raster Lease Guard

The adjacent patch is a proposed, untypechecked change, not live code. It borrows an authenticated ordered raster lease, validates its dimensions, extent and cumulative budget, charges the retained-work ledger for the lease clone and output slot, and keeps inline sample copying for existing sources. It also refuses to finish the asset phase if an advertised ordered asset is unavailable.

The caller must hold the lease for the exact snapshot revision and validate its blob root; no caller in this patch supplies that authentication. When the asset gains a blob discriminator, missing hydration must stay pending instead of entering the inline branch. The current patch alone does not implement that discriminator or connect mounted or export owners.

The appended proposed test uses the neutral scene fixture, real preparation and funded retirement owners, and checks pointer identity and lease release. It has not been typechecked or run. The patch also repairs the existing scene unit output helper to read paged samples instead of the removed `pixels` field.

The reduced `funded-arc-proof.rs` was compiled and run against the real compiled retained-work ledger and paged-list allocator, using the current raster struct declaration. It passed insufficient and sufficient copy-grant checks, pointer identity and Arc count. It does not validate the Draw cursor or funded final raster retirement.
