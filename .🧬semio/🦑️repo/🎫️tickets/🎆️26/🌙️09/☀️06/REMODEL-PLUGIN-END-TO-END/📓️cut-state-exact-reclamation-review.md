# Exact cut-state reclamation review

Read-only inspection on 2027-01-02; the release source is `e8b3f07b1e10b52d995efe04958d154b0ad90e4cac3fcc2d11f2e755a747039e`. No artifact, mount, allocation, lease, or floor was changed and no release build was started.

## Current observations

`/Volumes/SemioBuild/cut-state/b/birth-12e19d5115530ad3386a4c13` is absent from the current `b` listing. Its previously measured 12,791,812 KiB cannot be counted as current reclaim; no cause or physical space return is established.

`/Volumes/SemioBuild/cut-state/b/p-stranded-1797991107592` exists as a non-symlink directory, device 16777235, inode 7242039. Its `m` is a non-symlink directory on the same device, inode 6627824. Its immediate content includes browser, Vite and product state. These observations do not establish a complete mount, lease, holder, pin, write-quietness or identity proof.

`cut-state/b/l` and `cut-state/b/l/m` both currently report device 16777235; `l/m` is empty. The lease partition has `fixed.dmg` and `image.json`. This is consistent with the prior finding that its lease image is unmounted, not a proof that the lease registry is empty. The receipt's recorded device differs from the current device; this alone is not a verdict on its identity after a remount. No attempt was made to attach, recover, or alter it.

## Why there is no safe exact preview yet

- The mesh disk plan's `retained-births` category is rooted at `<worktree>/.cache/b`. Its collector checks the age and mount conditions but takes no lease or holder argument and has no exact dry-run mode. Pointing it at `cut-state` would both change its scope and bypass the requested custody checks.
- The leaked-birth policy matches `birth-<24 hex>` under `.cache/b`, not a products `p-stranded-<time>` root. Its sweep has a dry run but is not an exact alternate-state lease owner; it cannot prove this stranded directory eligible. The old ticket-only alias probe substitutes candidate and holder ports; it is not a supported custody proof.
- `partitionUseV1` derives checkout lease roots by finding the literal `/.cache/` component in inspected paths. A direct `/Volumes/SemioBuild/cut-state/b/...` query does not derive that checkout lease root. An empty holder response from such a query therefore cannot prove alternate-state leases absent. The schema's lease-image check also requires the mounted `l/m/data` to be readable when the image receipt exists.
- The compiler-specific quarantined-store retirement is not the products partition owner and its name rule is scoped to the compiler partition. It is not authority to remove this products state.

## Required owner route

The repository needs an exact, read-only owner preview bound to a declared machine-state root and the particular retained sibling, not an arbitrary recursive delete or symlink alias. It must fail closed until the real lease substrate is verified and accessible; use the correct original and retained resource identities, including waiters; exclude concurrent publication and active holders; and verify root/candidate identity, attachment and nested mounts, permitted content and full quietness under the owner's custody protocol. Any later execution must reacquire custody and revalidate identity and eligibility rather than treating a preview as a deletion grant. Tests need real held/queued lease, missing or unmounted lease, changed identity, nested mount, foreign content, active write, alternate root and live-lane preservation cases.

No supported exact preview meeting those conditions was found or implemented in this review. In particular, attaching the lease image or inventing an alternate-root alias would alter the custody situation rather than prove it. The prior 1,836,840 KiB accounting for the stranded tree is not an estimate of physically recoverable space on APFS. Blocker `g1-m01-317` tracks the missing route.
