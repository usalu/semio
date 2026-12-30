# Unit lane plan

The managed unit root /Volumes/SemioBuild/state/b/r/m/u contains q67691b and qa550d1 (semio-plugin-describe), and pf8c141 and p53f3b5 (semio-hub-nest-component). q67691b was used at 19:20 UTC; qa550d1 at 19:11:57. pf8c141 has a hold through 19:28:45 and was left untouched. p53f3b5 is a release-flavour lane used at 19:00; pf8c141 uses a different flavour, so its deliverable supersession and pins are not established.

The exact unit-cache operator in plan mode returned eligible for qa550d1 and p53f3b5. Their allocated du accounting was 1,442,740 KiB and 2,219,360 KiB (3,662,100 KiB total). APFS clone sharing means their unique reclaim is unknown. Plan eligibility is a point-in-time answer, not independent proof of deliverable supersession. The structured receipt is 🗑️generated/unit-lane-plan-20261229.json.

The inspected ~/.rb/pg/units and ~/.rb/nest/units have sealed directories, not a u/l/<lane>/lane.json layout. The earlier ticket identifies pg as served; no exact-lane operator plan or deletion was attempted there. A bounded recursive inventory of ~/.rb timed out and cannot establish the absence of deeper owners. No GC or cleanup ran.

Further identity review: qa550d1 and q67691b have matching lane version, flavour, session, agent, workspace, crate key, crate list and origin fields, but different product.json keys and semio-snapshot-root.json records. The newer lane does not prove supersession of the older product/source. Exact selected-lane GC rechecks physical identity, live holders, restart holds, active compiler/build references and preserves or refuses provenance ledger migration; no separate published-output pin check was established. Preserve qa pending its publication owner's proof.
