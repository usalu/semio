# WFC Descriptor Drift

The committed pair is `🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json` and `🛂️.descriptor.semio`. The prototype local iteration branch writes its emitted pair into the iterate deliverable, warns when it differs, and returns; the warning is not a startup refusal.

The registered `components describe` write path invokes the component driver with `generation: warm` and `describeMode: write`, and its describe stage emits from linked component output. `--snapshot-root` selects source for that driver; it is not an existing-model publication command. Retained model and prepared completion readers validate and read model pairs but no registered operation was found that publishes the existing held model directly into the live committed pair. Therefore an existing no-compile refresh path is not established. The exact model provenance comparison found 1,151 WFC rows matching current live bytes, but does not itself issue a descriptor-write authority.

## Writer and provenance authority

`settleComponentDescriptorV1` exposes write mode; its private `publishSemanticPair` writes exclusive temporary files and renames the Pack and JSON files in sequence. Each rename is atomic but the pair is not an atomic transaction. This function itself does not obtain a source lease, compare-and-swap the old pair, or recheck the worktree. The normal driver supplies a strict-verified semantic pair from its linked component.

`assertComponentCheckoutProvenanceV1` in live mode validates the complete canonical roster and digest, hashes each present source and verifies each declared absent source remains absent within the checkout. The previous 1,151 WFC rows are only a subset. This check is point-in-time and does not lock the shared worktree. Retained model and browser readers offer issued control, artifact leases and rechecks, but there is no existing no-compile publisher binding those proofs to an atomic paired live update.
