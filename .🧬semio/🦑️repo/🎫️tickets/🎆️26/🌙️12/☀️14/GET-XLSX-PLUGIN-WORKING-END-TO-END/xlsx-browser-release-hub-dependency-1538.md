# Pinned browser release dependency failure

The official browser-site release run `20261229T150933438Z-55636-1ppsdv` passed initial source admission with immutable checkout `1bbea6a11038a35103491366463e2a87420c7ee83b5bcd67e92796e92cd8623b`. It waited roughly 22 minutes for host capacity and then ran live Cargo dependency preparation as prescribed by the browser-site owner.

Cargo preparation detected a changed Hub workspace roster, replanned once and ran its schema and composition preparation. The run exited 1 when Cargo rejected the live Hub workspace. The first failing workspace member was `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/⛰️eurocode-ground/📦️packages/🦀️rust/Cargo.toml`, which declares `semio-hub-norm-eurocode-ground-en1997-editor.workspace = true`. The current Hub root lacks that workspace dependency. Initial member inspection found four Eurocode and four product-data package declarations with missing shared dependency entries. The parallel repair is checking the canonical manifest generator and all eight members.

The build did not produce a site artifact. The existing Pages receipt remains `cf26f14302db309cc4971790ce8f4c1369b5b691e892b250e441da5a734f7bb8` with 204 owned files. A separate local browser smoke against this exact older receipt is queued and will be recorded as baseline evidence only.

Native batch `20261229T145522980Z-27234-pdopo3` independently reached retained-command compilation and three tests failed before execution with two obscured E0433 diagnostics. The model-law route reached its separate capacity deadline without running. A one-package full Cargo run and a bounded metadata check with cached dependencies are queued. The scoped source used for the latter is held through the managed checkout ledger.

At 15:36 UTC the disk watermark was clear with about 35 GB available. The sole fleet host marked free in the 15:38 inventory had unverified setup readiness. Local execution remains the authorized route.
