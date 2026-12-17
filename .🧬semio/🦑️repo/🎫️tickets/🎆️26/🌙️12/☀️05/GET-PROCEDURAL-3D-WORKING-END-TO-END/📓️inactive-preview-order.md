# Inactive Preview Lease Order

Run `20261216T025941242Z-97011-1ryq50` observed an inversion but completed successfully, planning zero units. The requested Cargo store lease for `r/m/b/p` has rank 2 and was requested under the exclusive rank 7 `repo:compiler-writer:r/m`. The policy currently observes out-of-order acquisition; this warning was not a refusal.

`InactiveCargoRetirementScript.run` acquires compiler writer custody before calling `retireInactiveCargoStoreV1`; its owned path enters `withCargoCacheMaintenanceV1`, which takes `cache-prune` followed by sorted Cargo store leases before scanning. The safe direction is to acquire the maintenance leases first and retain them while taking writer custody, validating the original reservation and roots, scanning, recensusing, and deleting. Remove the inner reacquisition to avoid self-deadlock. Preserve wait, cancellation, and all custody proofs.

This requires more than reordering one call: the public retirement entry requires writer custody and historical maintenance separately holds image-exclusive custody before its callback. Both paths need coordinated ownership changes. Existing real-lock tests in `🧹️pruning/🔒️store/🧪️tests/🟦️.ts` and compact custody tests in `🏪️budget/📜️history/🧪️tests/📦️compact/🟦️.ts` provide seams. A regression should use issued controls and actual locks to verify acquisition order, contention before scanning/deletion, cancellation, release, and historical custody. No runtime changes were made.

## Ownership obstacle

The same retirement API is also called by `recoverCompactCompilerHeadroomV1`, from the recovery callback of `withCompilerInitialHeadroomV1` while its authentic exclusive writer is already retained. That recovery intentionally uses a nonwaiting maintenance attempt and defers prune contention. Moving Cargo maintenance leases outside writer custody at the retirement API alone cannot change that caller’s acquisition order; changing its lifecycle must retain headroom admission and every existing writer operation without deadlock. Historical maintenance independently creates its private authenticated scope only inside Native image exclusive custody. Moving its coordination outward needs a new exact proof tying the pre-acquired Cargo leases to the historical roots, the same issued invocation, and the still-live image writer.

No small change was found that preserves all three paths and their custody. The inversion remains an observed warning under the current policy. No runtime edits or retirement were made, and no red/green claim is made.
