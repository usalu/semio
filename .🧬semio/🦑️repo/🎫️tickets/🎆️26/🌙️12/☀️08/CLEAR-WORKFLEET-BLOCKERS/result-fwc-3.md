# FWC round 9: fleet readiness at 16 Dec 15:15 to 15:45

## Per worker, first blocker (source: fleet_status workers section 15:17; fleet_why_not_ready could not run, see Tools)
| worker | liveness | stage | first blocker |
|---|---|---|---|
| m01 | working | repo-mcp | 40 failed attempts in 12 h, 0 ok; no fault text kept; calm memory, 56 GB free |
| m02 | offline 12.8 h | workspace | no sign of life (record 46,000 s old) |
| m03 | working | repo-mcp | 17 failed / 11 ok; warden cancelled its stage 15:07 (swap 115 MB/s); free disk 10 GB (55 GiB sparse lane images) |
| m04 | offline | native | stale fault (record 9.4 h old): relinkDependencyOwnerLinksV1 is not a function. Nothing in the current tree calls it (see m04) |
| m05 | offline (windows) | native | no sign of life 1.4 h; 9.5 GB free |
| m06 | offline 32 h | native | no sign of life |
| m07 | silent | workspace | record 7.8 h old; 12.7 GB free, 176 GB of sparse images |
| m08 | working | workspace | 10 failed in 12 h; 24 GB free |
| m09 | absent | | enrolled, never wrote a record |
| m10 | offline | native | warden hold: 883 MB available vs 9011 MB floor; swap 15.5 GB, compressed 11 GB, level danger |
| m11 | working | native | warden cancelled its stage 14:55 (5.8 GB); 5 failed |
| m12 | silent | repo-mcp | level danger, swap 16 GB, hold, 82 MB/s swap-out; 37 failed in 12 h |
| m13 | silent | repo-mcp | disk-warden-hard on /: 12.6 GB free, 11.7 GB committed to sparse images; the lane image is refused (host-free) |
| m14 | working | workspace | 15 failed; 22 GB free; ticket output 22.9 GB |
| m15 | working | workspace | 6 failed |
| m16 | working | repo-mcp | 40 failed in 12 h; warden cancelled its stage 15:07 |
| m17 | silent | repo-mcp | install exit 75 (fault), swap 28 GB, compressed 4.7 GB |
| m18 | silent | repo-mcp | 30 failed in 12 h; duplicate host name uelis-mac-mini |
| m19 | offline 7.7 days | repo-mcp | repo-cli lib compile error, no sign of life |
| m20 | working | workspace | calm; 12 failed; duplicate host name |

Pattern: the working ones fail stage runs repeatedly (m01 40, m16 40, m12 37 in 12 h with 0 to 1 ok). The sealed-start tooling fault (below) and the reboot at about 14:25 (fixed images detached, RCU re-attached them 15:2x) explain the repo-mcp failures; the memory warden cancels the stage itself on m03, m08, m11, m16, m17, m20 (swap-out above 100 MB/s while the stage holds 3.4 to 5.8 GB).

## Signed green receipts
- The lander side works: /Users/Shared/semio-store/v1/fleet/green/darwin-arm64 holds 24 receipts, all signed (signature.origin = publisher), the newest published by g1-m08 at 14:26 (dispatcher field present), earlier ones by g1-m01 and g1-m18. So workers do publish signed receipts after their own build.
- Adoption could not be shown working: the receipts are keyed by contract digests of the checkout, and the live tree moved after each publication (not measured: running greenContractsV1 needs the tools).
- The working tree lost the export side of green-generation (greenPayloadArtifactsV1, greenPayloadIdentityV1, greenReceiptVerifiedV1, greenVerifiedV1, greenReceiptTextV1, greenSignV1, dispatcher). Cause: the same reassert of old bytes by workers (WRV 89b), all five files of the directory were rewritten to HEAD bytes at 15:20:42; HEAD never had the signed design. The client importer (🟢️green/🟦️.ts) and the ready sidecar had it, so every sealed promotion failed (exit 75). Repaired at 15:29 (the version on disk now exports everything; my copy in T/fwc-drafts/green-generation/); promotion works again (snapshots entry, cache, pinned, task, utility, ledger promoted).
- Defect fixed in the ready sidecar: supersede passed `new Set(receipts.map(row=>row.signature.value))` as verified set, which never matches the verification keys, so a worker would never cancel its own compile for a green receipt. Now the sidecar verifies the receipts against the fleet registry asynchronously (cache, refreshed on every call, `verify` injectable) and decides on the verified set. Files: sidecar ready `🟦️.ts`, its test (signed row with a test key, injected verifier), client `greenRegistryVerifyV1` takes `Pick<FleetFetchContextV1,"root">`. Not run (see Tools).
- Open: the module on disk keys `verified` by a digest, so `new Set(verified)` is accepted; the signed test of the lane that wrote it expects false. Also the old green-generation tests (tests/🟦️.ts, 🔣️.json, 🐍️.py) are unsigned and need the same update.

## m04
`relinkDependencyOwnerLinksV1` is referenced only by `♻️collection/🧪️tests/🔗️relink.ts` (plus json, py oracle) in the current tree; no export, no caller (audit GET-CAD bootstrap-relink-audit.md says the same). The fault record is 9.4 h old and m04 is offline now, so it came from a mixed generation of that machine (the caller existed there). In reach: nothing without the tools; the orphan test is red (missing implementation) and belongs to the dependency owner lane; m04 needs a restart on the current tree.

## Memory (m10, m12, m17)
Facts only from the status: m10 compressed 11 GB, m12 9.6 GB, m17 4.7 GB compressed plus 28 GB swap-used, subject memory (managed) only 5 to 7.7 GB, so most of the swap is not held by managed subjects now; the warden kills its own stage and tests (2.3 GB test vs 1 GB grant on m10) but the stale swap stays. Product-side proposal (not built, needs Rust or the tools): on danger with only stale swap, trigger a purge of idle compressed memory or restart of the bun sidecars that held it; attest memory facts per process were not readable without the tools.

## Disk (m13, m03)
Free space is not the issue but the sparse lane images: m07 176 GB, m12 61 GB, m14 73 GB, m16 87 GB, m13 107 GB (committed 11.7 GB against 12.6 GB free). Product gc does not shrink them (RCU round 2 proposal 3: reclaim idle lane images). `fleet collect` could not run (tools).

## Reader "Connection refused"
RCU round 2: reboot detached the fixed cache images, replica daemon did not run, sidecars (scheduler 8980/8981, cache 6094) down; RCU re-attached the images and restarted `repo replica run`. Not re-read by me.

## Tools (the blocker for everything above)
Every `repo` verb that loads the TS tool (why-not-ready, test-file, collect) ends exit 75: first "@semio-tech/process not found" (images detached), then sealed promotion refusal (green exports, repaired), and now SEMIO_INSTALLED_DRIFT `typescript/package.json (typescript@5.9.3 -> 1.0.0)` in the sealed loader (CRT 48, TXG 15:27, WRV 15:3x see the same). My reading of the loader: installedResolve takes the first N path pieces after the last /node_modules/ (N = parts of the target "typescript/package.json" = 2), so a resolved path under node_modules/@semio-tech/<pkg>/... makes it read that workspace package's package.json (version 1.0.0). Bug in the loader: the target of a subpath specifier ("typescript/package.json") must use the package name only (1 piece, or 2 for scoped). Fix location: the sealed loader generator (`🏛️sealed` loader template, string `installedResolve`). Not changed (sealed code, Rust-free but flight-bound, no way to run its tests now).

## Not done
No test run (tools down), no flight, no gc, no memory fix. Everything listed under "fixed" is bun-untested.
