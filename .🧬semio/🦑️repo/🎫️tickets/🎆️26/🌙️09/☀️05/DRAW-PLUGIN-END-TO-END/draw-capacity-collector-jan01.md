# Native admission and local collectible-process discovery

The managed native run `20270101T103925219Z-15475-hldray` still reports running and unverified. A contemporaneous capacity sample reported ten active grants and thirteen waiters, a 2,457 MB floor and 23 MB negative admission headroom. Headroom is transient, not an ETA.

The supported scoped dry run `repo fleet collect g1-m10 --what=leaked-processes --dry-run --wait=15 --json` completed as `20270101T130640484Z-71919-4168bq`, request `cc5fe000d903`. It reported no collectible items and zero bytes: 23 candidates kept for live ownership, one for a grant, and four by kind. The command help says this class considers repository-owned work only, reparented to init or a reaper, not covered by a live grant, at least 15 minutes old and at least 64 MB. This is eligibility for a future collector, not authority to terminate a listed live process. The dry run removed nothing.

The separate local `repo doctor --fix --dry-run --only=processes,capacity,sessions --json` reported no repairs, while retaining blocked capacity findings. Neither command establishes that all live work is useful, nor that stopping it is authorized. No live process, capacity policy or watcher was changed.
