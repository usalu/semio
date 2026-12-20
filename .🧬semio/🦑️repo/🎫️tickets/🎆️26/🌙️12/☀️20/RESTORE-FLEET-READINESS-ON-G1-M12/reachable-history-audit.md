# Reachable Git History Audit

For remote losing versions still absent from the current file, local lost directory and fleet blob store, this read-only audit enumerated objects reachable from local refs for each exact path, filtered blob sizes, and checked SHA-256. It does not cover unreachable objects, other machines, renamed paths or unrecorded edits.

| Origin | Path | Matching blob | Path objects | Size candidates | Note |
| --- | --- | --- | ---: | ---: | --- |
| g1-m14 | .git/objects/11/f1501c8838e9019a371cf6035b3ab26c150669 | none | 0 | 0 | Git object ID is present; compressed byte identity unproved |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json | none | 42 | 0 |  |
| server | ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock | none | 43 | 0 |  |
| server | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts | none | 4 | 0 |  |
| server | ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock | none | 46 | 0 |  |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json | none | 41 | 0 |  |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts | none | 40 | 0 |  |
| server | ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock | none | 43 | 0 |  |
| server | ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock | none | 57 | 0 |  |

No conflict was acknowledged and no retained content was overwritten.
