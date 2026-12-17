# XLSX Store Decision Handoff and Native Retirement Admission

December 13, 2026.

The staged array preparation now keeps the forward decision in an owned slot between the decision reply and the Store's separately paid transfer. Cancellation before transfer splits the original decision under a grant, retires the admitted diff through its typed native ticket, and then drains the original diagnostic ledger. Unchanged and refused decisions share the diagnostic close path. The parent keeps ingress until the forward branch and decision slot finish. A pending initial ingress callback also blocks shutdown before either branch has been selected. [Parent preparation](🗑️generated/forward-store-owner/preparation.rs). [Owned forward branch](🗑️generated/forward-store-owner/branch.rs). [Decision slot](🗑️generated/forward-store-owner/decision-seat.rs).

The staged original receiving contract now carries a minimum copied-item count from the selected retirement quote into the construction grant request. The stored count is reused on grant recovery. The Member construction recipient checks it against the actual caller grant. The native frame cancels a deficient grant before effect execution. The semantic-close candidate requests the selected floor on fresh receive and recovers it from the resident frame on continuation. [Native item admission patch](🗑️generated/native-retirement-items/selected-retirement.patch). [Semantic receiving patch](🗑️generated/native-retirement-items/semantic-items.patch).

## Verification

- Six focused tests passed in `20261213T214851605Z-99982-tqh5qj`. They compile the staged parent, forward branch and decision slot against modeled Store owners. They exercise a suspended initial ingress, denied shutdown, one-shot unchanged transfer, cleanup of an admitted decision before transfer, and a two-item native diff recovery. The less-funded recovery leaves the original ticket pending. The model also checks that ingress closes after the forward branch.
- Two extracted native grant recovery tests passed in `20261213T215054450Z-1644-winz4w`. The real staged frame method cancels a one-item grant for a two-item action, preserves the floor across a pending reply, rejects a different issuer, and accepts a matching two-item recovery grant.
- Read-only applicability checks passed for the five-file native admission patch and the semantic receiving patch in `20261213T215054450Z-1644-winz4w` and `20261213T215146652Z-2506-hayra0`. These checks did not build the combined production crate.
- The separate selected-item owner and router candidate has a passing extracted Flight test. It still needs complete quote implementations for the retained children and integration with native admission. The source-port candidate has six reduced tests covering typed borrowing, replay identity, and dispatch symmetry. It still needs to be threaded through the actual PagedOneItem lifecycle. [Owner/router status](🗑️generated/store-close-items-contract/README.md). [Borrowed source status](🗑️generated/store-close-source-port/README.md).

## Remaining live integration

The concrete parent exposes original-loan decision and close methods. The live retained mutation trait and PagedOneItem entrypoints still do not supply all those inputs. The selected-item contract, source-aware edit and replay calls, and durable Unchanged variant need one combined production build. Restore and ingress retain distinct quote paths in the staged parent and still need complete production item quotes where their children require them. The real registry has yet to select this concrete array owner.

The work remains staged inside the ticket. No shared product files were changed. The latest status marks g1-m11 retired and shared-source trust blocked, with 3.48 GiB free below the earlier 8.0 GiB production build admission floor. The release outcome still needs mounted paste, undo, redo, save, independent reopen, and editor throughput verification.
