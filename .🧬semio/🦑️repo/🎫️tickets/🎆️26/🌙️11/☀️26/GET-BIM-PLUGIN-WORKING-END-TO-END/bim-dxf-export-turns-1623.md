# Sheet DXF export turns and native release status, 30 December 16:23 UTC

The exact release source draft is `🗑️generated/sheet-draft-1622.json`, SHA-256 `2eb6b3439a292b13843271fd6e1393480e3224c99f1003412b096a477f827d14`. Materialization verified all 87 frozen preimages and content objects in `20261230T162238363Z-28495-hkvilt`. Readback then checked each object digest, path length, JSON and TypeScript parse in `20261230T162253228Z-29201-gp7zxq`.

## Record serialization

The draft now yields between DXF header variables, LTYPE, LAYER and STYLE rows, auxiliary table tags, and entity records and polyline vertices. The exact extracted writer with schema stand-ins produced the same bytes as the general printer across a large neutral data vector. The previous core failed the turn count bound in `20261230T161835493Z-16988-1adf9z`. The updated core and independent SQLite tag ordering and per-turn counts passed in `20261230T161835485Z-16989-k47hs8`. A record can still have multiple payload tags and an arbitrarily large individual field. The unit test covers bounded record count, not a byte ceiling or deployed latency.

The [DXF command audit](bim-sheet-cancellation-audit-1618.md) identified a full-model name scan before each command advance plus a synchronous geometry assembly after underlay preparation. The draft command fragment `bim-dxf-sheet-command-fragment-1620.json` (SHA-256 `f3e3645712f85108980ea182a564d6f8375864dbee632fd30b60d880cb85dcdd`) runs DXF directly on the captured model snapshot, looks up an explicit sheet without ordering the set, and exposes separate English and German references, geometry and serialization stages. Its isolated exact method test and SQLite phase order passed in `20261230T162200323Z-26823-hwh8fg`. It uses a separate staged geometry interface and is excluded from draft 1622 until that interface is wired and checked. The isolated test has stand-ins for the geometry and does not cross the retained-command framework or browser transport boundary.

The [stroke-font cursor draft](bim-dxf-font-cursor-1618.md) passed isolated Rust and Three.js parity. The cursor is still outside the candidate closure. Connecting it to mounted DXF reference replay requires owned lifetime and cancellation handling. The separately drafted retirement changes require Cargo dependency review.

## Native release and Pages

The exact native resolver `20261230T160755434Z-88724-v4z5k0` is live at item 1 of 254. Its child `20261230T161154543Z-98720-6uzewg`, PID 98720, holds the matching waiting request `d0ccb5dd51dca2a3d105de0e67f2a2a8`. The agent authenticated the exact child and raised its request to top with the repository scheduler. Host admission, memory and swap limits remain active. The resolver, child and readback watcher `20261230T161000923Z-93799-s0avhu` were each confirmed live at 16:22. The first 512 MB grant has not been admitted and the `anw` lock group has not appeared.

The local Pages checkout has release descriptor SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. The new package still requires native lock verification and compilation, packaged-browser interaction, visual and speed acceptance, both historical upgrade cohorts and verified local installation. The existing interaction and packaging fixture evidence is in [the prior checkpoint](bim-release-recovery-1614.md).

## 16:29 update

The current Cargo-neutral draft is now `sheet-draft-1625.json`, with 87 paths and SHA-256 `dc1761f0bd0d5089b86dd94728fcf68555a7ece1ac9e96af2842c49451144190`. It includes the three localized DXF phases and avoids whole-model naming during DXF export. Geometry preparation still runs in one turn in this draft. The exact proxy tests passed for both current and proposed incremental variants in `20261230T162500958Z-35678-pjalts` and `20261230T162501080Z-35679-37uvpr`. The current draft readback verified all 87 source objects in `20261230T162548337Z-38122-x06hwg`.

A separate reviewed Cargo layer can now be closed over this exact future parent. It permits reviewed Cargo manifests, separates manifest and source stages, detaches the lock in the writable native overlay, verifies the complete native lock group and seals the derived ledger. It refuses hand-authored Cargo.lock input. The existing Cargo-neutral path and the incremental fixture passed both tests with 46 assertions in `20261230T162840881Z-46543-et9h59`. The fixture exercised native overlay, lock verification and sealing with a deterministic test port for Cargo. A real second resolver still needs the successfully sealed parent.

The [DXF Cargo layer review](bim-dxf-cargo-layer-review-1629.json) pins 13 paths, including the two dependency manifests and the exact command preimage in draft 1625. Its SHA-256 is `22b027c14519785ed90f70151f28125baf82e71795b8983d330af5d4a2d97baf`. The [geometry](dxf-geometry-review.md) and [text replay](bim-dxf-text-mount-1626.md) sublayers are pending native verification. Exact geometry advance passed typed-stub validation for single-item and zero budgets, ordering and fill in `20261230T162925908Z-48732-wnxqrh`. Mixed and block DXF input still needs fully resumable replay. Single geometry items and sheet-mark setup can still be large.

At the latest recorded readback the parent resolver, first Cargo child and watcher were alive. They had produced no native lock group or Pages candidate.
