# Native Lane Image Installer Repair — 2026-12-13

The managed native installer reported E0425 at image-shards lane-growth calls to lanes::lane_image_path and lanes::lane_need_bytes. These are restored in the canonical Rust lanes owner. The former follows the TypeScript ledger-relative path; the latter follows measured total bytes for the lane affinity and its retained peak, falling back to other lane sizes when no own evidence exists. No installer was started here.

Native lane measurement also had a separate authenticated wire drift: it wrote atMs, while the TypeScript owner reads measuredMs; it omitted affinity peaks and settled sizes. Native now writes the shared shape and raises the two schema-named evidence records using the existing monotone best-effort contract. Native freshness reads measuredMs. The lane schema now carries the already-authored lane.settled layout.

Two focused Rust filesystem laws cover path, absent evidence, affinity, retained peaks, fallback, and the measurement wire. They have not been compiled. Scoped repo limits passed after the repair. A pinned rustfmt request waited for full machine capacity and was canceled before it ran.

Existing TypeScript image suite: 23 passed and 2 failed (run 20261212T232920929Z-49140-utxsm0). Affinity/peak laws passed. The two failures are existing growth expectations: host-free refusal instead received birth, and 32 GiB at-cap instead received growth to 44 GiB. They are being examined separately; neither is evidence of a Rust compile pass.

## Platform image ceiling

The host-growth expansion in the TypeScript growth planner applied to the very same shard resized by the lifecycle. It could expand a macOS image already at 32 GiB beyond the schema platform ceiling, while Rust, the independent Python oracle, the measured unmap protocol and lane-growth contract retain that ceiling. The normal Rust partition rule does not supply an overriding maximum. The TypeScript planner now uses the shared platform/rule/volume cap directly, preserving the existing host floor and commitment checks.

The separate birth fixture now derives the current volume floor and verifies the 13 GiB remaining room with SQLite. The lane-image suite passed 25/25 (run 20261212T233322630Z-52472-quw0d9); the growth suite passed 11/11 with two macOS real mount/detach tests filtered (run 20261212T233322630Z-52471-t861w5). Growth coverage includes the independent Python oracle and seeded corpus. Scoped repo limits passed. No image was mounted or resized during these checks.
