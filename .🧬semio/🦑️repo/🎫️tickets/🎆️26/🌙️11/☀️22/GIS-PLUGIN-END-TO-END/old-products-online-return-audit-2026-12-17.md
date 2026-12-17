# Old Products Online Return Audit

The current fixed-image reclaim adapter in the repository storage reset owner explicitly throws `Scoped fixed Native reclaim adapter unavailable`; older image-reclaim notes describe a previous implementation and cannot establish a presently callable online operation. The earlier exact native owner receipt reported `not-due`; it is a point-in-time measurement, not evidence that the full backing allocation is free or reclaimable.

The process image library contains a macOS online kick, which creates and mounts a sibling APFS volume and writes and deletes a canary before returning blocks. It does not detach the busy volume, but it does mutate the image and so is outside this audit's explicit constraint. The source also exposes a shard kick mechanism; no current authorized fixed Products owner invocation was established. The separate offline reclaim requires exclusive custody and detaches the image, and whole rotation refuses a persistent-state journal. Neither is an acceptable shortcut here.

The old Products mount contains named persistent state and many product directories. A previous bounded physical inventory did not establish an individual multi-gigabyte immutable candidate with a retirement receipt; current `SEMIO_MACHINE_STATE_DIRECTORY` routes new work to a separate state root but is not evidence that old image data can be moved or removed. No documented, owner-authorized live relocation of only immutable reproductions was found in the inspected storage scope. The apparent image size is not proof of recoverable host blocks.

No build, promotion, command with storage effects, image mutation, relocation, detachment or deletion was performed. No safe reclaim candidate was established under the given constraints.
