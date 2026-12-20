# Earlier Unavailable Remote Versions

The replica ledger marks these remote losing versions unavailable; none matched the local lost directory. This read-only scan checked the current file and at most 30 path-specific commits reachable from local Git refs. An unmatched row is not proof of data loss or of availability elsewhere.

| Origin | Path | Match | Commits examined |
| --- | --- | --- | ---: |
| g1-m14 | .git/objects/07/3b25e0e581b1985a9a3e7780e283cf944d818e | not found | 0 |
| g1-m14 | .git/objects/08/8f34e6311dd7a26bfc15510b703c403e040afe | not found | 0 |
| g1-m14 | .git/objects/11/f1501c8838e9019a371cf6035b3ab26c150669 | not found | 0 |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json | not found | 30 |
| server | ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock | not found | 30 |
| server | 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts | not found | 8 |
| server | ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock | not found | 30 |
| server | 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json | not found | 30 |
| server | 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts | not found | 30 |
| server | ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock | not found | 30 |
| server | ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock | not found | 30 |
| server | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/🦀️.rs | current file | 0 |
| m08 | 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️tool-records/🦀️.rs | current file | 0 |

No conflict was acknowledged and no retained content was overwritten.
