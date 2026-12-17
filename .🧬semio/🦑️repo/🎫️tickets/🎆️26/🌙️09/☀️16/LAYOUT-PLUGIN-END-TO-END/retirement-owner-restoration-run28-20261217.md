# Retirement owner restoration for Run28

The live decoding retirement source still matched Run27's `f8701d8b3334` byte-for-byte, but its standalone Cargo manifest was missing; more than 60 live package manifests still named that owner. This was an incomplete split, not a coherent decoder-owned replacement. Restored the exact owner manifest from the proven cut and the missing direct dependency in `🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml`. The mounted step core directly refers to the retirement crate.

Surgically restored the owner package row and 65 retirement dependency edges in root `Cargo.lock`, only for package rows whose current manifest declares the dependency and whose Run27 lock proves the edge. Restored the typed-operations to declaration tool-records lock edge, likewise backed by both current manifest and Run27. No whole lockfile was copied. Static reread found no remaining missing edges among those supported rows; four additional manifests declare retirement only under dev-dependencies and were absent from the proven root-lock rows, so they were left alone.

No Cargo build ran. The source cut and manifest evidence establishes the recovery, while a future managed build remains the compile validation.

The integrated preflight also found an orphan `semio-repo-cache-gc-in-use` block. All workspace Cargo manifests were scanned with no owner or dependency, and all other root-lock package rows had no dependency on it. Removed that one block from the reread live lock. A final static recheck retained the restored owner and edges and confirmed the orphan absent.
