# Signed Owner Preview for Unreferenced Fleet Content

`repo fleet collect g1-server --what=content-store-unreferenced --dry-run` signs a preview for a single explicit cache host. The request schema, request construction, public parser and worker pickup reject mixed classes and execution without dry run. The ordinary default collection classes and their behavior remain the same.

The cache host inspects the exact CAS root used by its running service. The new class requires the normal collector lock and caps the operation at 60 seconds. It supplies no external collection areas and uses the existing unreferenced-only CAS selection, which preserves live leases, pins, linked objects, holder references and young objects. The signed result gives the eligible objects and bytes. A locked or incomplete scan gives a refusal and no successful estimate.

| Check | Result |
| --- | --- |
| Public scope regression | Reproduced the previous unknown-class error, then passed all six neutral scope cases |
| Fleet and withdrawal suites | 40 passed |
| Independent signed owner test | AJV validated request and result. SQLite independently counted the eligible physical blob. Pinned, leased, young and eligible blobs all survived the preview |
| CAS lock regression | The scoped dry-run returned locked while another collector held the CAS. The existing lockless sweep continued to behave as before |
| Fleet help | Exact per-language Fleet help and the full catalogue comparison passed. The authority-derived fixture now contains the missing `test-rust` row and matches current `capacity run --queued-since` help |

The public command refused the new class without `--dry-run`. Its signed preview reached the genuine `g1-server` owner as request `6ade712e4836`. The running owner returned `unknown-class` with zero bytes, so this test exercised the live request transport and the existing owner’s safe refusal. The updated owner needs the normal service rollout before a live preview can report eligible bytes. The earlier real named task reached content upload and returned HTTP 507 before assignment. No shared CAS content or reserve settings were changed.

[Regression](🗑️generated/routes/fleet-unreferenced-red.log) · [Fleet and withdrawal suites](🗑️generated/routes/fleet-unreferenced-green.log) · [Collector lock](🗑️generated/routes/fleet-unreferenced-cas-lock.log) · [Bilingual targeted help](🗑️generated/routes/fleet-unreferenced-help-targeted.log) · [Public scope refusal](🗑️generated/routes/fleet-unreferenced-public-refusal.log) · [Genuine owner response](🗑️generated/routes/fleet-unreferenced-public-owner.json) · [Named task upload result](dashboard-enrolled-content-store-audit.md)

The cache owner handed over automatically at 09:29:01 UTC. The next signed preview, `8b8cf0488b01`, reached the updated scoped collector and ended after 60.375 seconds with the configured deadline, zero bytes and no successful plan. The signed result does not distinguish lock wait from elapsed scan. Registered status still reported 13,439,995,084 effective free bytes, equal to reserve, and 43,445,628,928 backing free bytes against the backing reserve of 79,573,006,745 bytes. The local scheduler and cache owner received no management signals from this check. [Handover observations](🗑️generated/routes/fleet-owner-rollout-observations.jsonl) · [Updated owner signed result](🗑️generated/routes/fleet-unreferenced-public-owner-new-generation.json) · [Full catalogue comparison](🗑️generated/routes/fleet-unreferenced-help-full-fixed.log)

The ordinary post-handover signed test again reached the candidate `g1-m06` upload and received HTTP 507 before the scheduler started a stage. The owner reported 1.28 GiB held against its 1.25 GiB effective cap and 12.52 GiB effective free at the 12.52 GiB reserve. No eligible cleanup plan was available for an apply. [Post-handover signed task](🗑️generated/routes/dashboard-named-signed-product-checkout-after-rollout.json) · [Refreshed signed peer readiness](🗑️generated/routes/dashboard-enrolled-preflight-after-rollout.json)
