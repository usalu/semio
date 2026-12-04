# Energy composition caller recovery

The actual EnergyModelEditor and EnergyModelViewer are registered through their respective Cargo library roots. Their snapshot owns `structure` and `zones` child fields, and `snapshot::reference::energy_child_restore_projection` constructs the canonical projection. Both registered surfaces inherited the fail-closed loaded-parent projection defaults. They now delegate borrowed and paid projection to the existing shared snapshot and plugin implementations, including the existing paid demand. This does not implement owned-page projection hooks.

The caller corpus next failed on plugin child staging dispatch. Its current source implements only child history operations; the canonical projection calls reside in the adjacent ingress source, which remains a separately registered corpus row. Removed only the stale dispatch row.

The new language-neutral registered-surface vectors and strict JSON schema are read by the actual composition Bun suite. Its law resolves the real library root through each Cargo manifest, checks the trait implementation and canonical delegation, and uses SQLite JSON enumeration to independently check row count and uniqueness. The law failed at the missing editor adapter before the production change.

Validation: `repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🧬️schema/🧩️composition/📥️admission/🧪️tests/🟦️.ts` passed 9 tests and 417 assertions. Scoped `git diff --check` passed. This is source-level validation; native Rust type-check and runtime projection behavior were not run because active native jobs have priority.
