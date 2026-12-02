# Result H352: landing train A (successor of H327)
Tool: MY/H352/land1.sh <logdir> <id> <stage...>; logs W/🗑️generated/H352/ (train.log, land-<id>.txt).
## Landed (11/30)
H289/stage-nomake; H284/stage-1; H351/stage; H301 (H353/r301); inp-a3 (H353); H357/s2+s3; H355/stage-2; H303/stage-bindings; H357/s1+H310 warden-types (H358/m357r); H294 B+limitsuite (H358/h294bc); H354/ledger; H363/stage; H363/stage-2; H362/s2; H367/stage. (slicedts skipped: landed by H368-live-typecheck.)
## Red / open (see coordination.md lines "H352 RED")
H305 chain (old SP paths, replaced by H354 chain: capacity/ownership/reclaim stale at cache-gc/command), H293 H91/H94 (conflicts), inp-b + H361/A (envelope fixture live-red, now baseline gate), H355/stage (5 live-red real-rustc unit-cache tests), H362/s1 (capacity infra), H323/H285/H360/H307/H298/H296 (stale; repaired paths by H358/H368), H281/H284-2 landed by H358.
## Also landed: H363/stage-3 (rollback stage-3-20261130T094324-e64aed)
## Retired 10:50: nothing in flight
H361 A+stage and H355 stage restage needed (conflicts, see coordination).
Also landed: H361/stage-A. H361/stage (verb-options) stale at land/⌨️command/🟦️.ts.
