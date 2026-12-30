# BIM frozen overlay execution research

Read-only source review; no build or native process was started.

The desired command is `repo run @semio-tech/framework-os-dev:build-bim-react-release --source=snapshot --language=en`. It captures a consistent root-mode source cut, leases the lane through its child and binds its graph and result to that cut. A snapshot pin is a task-and-roots lane identity, not the digest of an unrelated checkout-snapshot receipt. The checkout snapshot used by bim-frozen-lock.ts is a different API and its frozen sourceCut identifies the pre-overlay base; it does not identify a build of the combined candidate.

## Overlay constraints

`landBatchV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts` reads individual changesets, checks chained bases and prerequisite receipts; private `landClosedLockV1` validates exact closure, all source IDs and receipts, complete lock-group digest/count, matching source pins/inventory, disjoint lock paths and no duplicate IDs. It is not an exported read-only preparation function; invoking the landing flow may enter admission, gates and live grouped apply.

`withStageOverlayV1` in `🚉️land/🎭️stage-run/🟦️.ts` leases a managed pool overlay and holds it during its callback; it syncs the supplied root then overlays changes and releases the lease when the callback completes. Its multi-directory argument uses `stageBatchInputsV1`, which requires a bounded disjoint single source closure and explicitly refuses lockGroup and requires entries. Therefore it cannot accept the source closure plus receipted native lock group and dependent renderer follow-up as that batch. The single-stage path merely reports stale base count; it is not itself a closed-lock validator. No safe claim that the resulting overlay has the required combined provenance follows from calling it.

Moreover, `snapshotPrepareRunV1` in `🏗️build/📸️snapshot/🟦️.ts` explicitly refuses a required or fresh source snapshot when `snapshotOverlayRootV1(asked.root)` detects an overlay. Thus launching the ordinary requested `--source=snapshot` command from a managed overlay root is not a supported route; it refuses rather than producing the requested snapshot. A bare inline run would not establish equivalent immutable build custody. Do not copy/mutate a retained checkout snapshot or strip markers to evade these checks.

## Safe direction and remaining proof

The clean path needs an owned repository interface that validates the complete ordered source/lock/deferred closure under the same closed-lock and chained-base rules, holds a physically isolated overlay through execution, and creates a new build snapshot through a supported source ingress that explicitly accepts that verified overlay. Such an interface is not established by the inspected APIs. Alternatively, once the authorized stage landings are applied and independently read back, the ordinary command above is already supported. No live landing is implied here.

Keep the original held snapshot lease through any use of its base and verify its exact input plan, staged object bytes, prerequisites, deferred before hashes and lock provenance. Capture a new combined-candidate identity and its task-and-roots build snapshot receipt; the original checkout sourceCut and prior task anchors cannot be relabeled as the combined build. Retention under `--snapshot=sha256:<digest>` requires a matching task-and-roots lane that remains available; it cannot manufacture or carry forward the prior candidate anchor. Artifact and package provenance must bind to the actual new receipt and declared outputs, and the final candidate must still undergo conformance, build, behavior and browser validation.
