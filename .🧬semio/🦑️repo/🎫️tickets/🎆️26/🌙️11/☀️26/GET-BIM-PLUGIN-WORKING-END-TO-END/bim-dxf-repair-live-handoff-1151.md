# BIM DXF workspace repair and live release handoff

The full preflight found a Cargo error in the original 1739 review. The Sheet DXF crate uses `semio-framework-value = { workspace = true }`. Its declared BIM model workspace does not define that alias. The old native run was waiting for one of 254 Cargo workspaces and its source could not resolve the missing dependency when the owning crate was reached. The independent [workspace alias audit](bim-dxf-workspace-alias-audit.md) verified the owner, preimage and actual package target.

The repaired review `8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73` adds one workspace manifest row for a total of 24. The exact owner preimage is `659af9b5ef0c8ec9cd2b3bc772e9e294f9c6ee7aa92b4f015156cae62ef4d067` and the corrected object is `e8811db30fa04fd4ba0b6c02e3f29b4401dd18c3127c2f5273034978d3ef7853`. Run `20270101T114449769Z-94462-bymtdu` confirmed with an independent TOML parser that this is the only workspace alias change and that it names the intended crate.

The [projected lock census](bim-dxf-lock-plan-census.ts) checked the original approved manifest bytes on the active overlay, projected the pinned repair, and ran the real stage owner planner over 5,985 manifests. It returned 9 affected workspaces out of 306 in run `20270101T114530825Z-95187-vukq0q`. This was a verified plan, before any repaired Cargo lock ran.

## Release ownership

The superseded waiter `20270101T105841690Z-38413-ips8zy` was retired while it was waiting for capacity and held no Cargo child. The managed cancellation `20270101T114716159Z-97053-97epec` checked the process ancestry, precise waiter command, plan and review pins, and absence of any later source receipt. The old r09 coordinator and watcher both reached terminal failure and released custody, and the managed lease report showed no owner for the old stage. The initial and 1625 source receipts were reused through their existing verification.

The [repaired selector](bim-repaired-release-layers.ts) replaces only the 1739 input on the corrected release path. Its pin is `31eed471804fe9f1abf67580d1fdc069ea65ca2d92a8f7dbf60d2ae41aa1c10b`. The historical approved selector again matches its original `923268659d101c08035c850292b833f0aec0b71e12b722198003a90993db8c52` bytes. The live direct runner is pinned to repaired launcher `25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b`. The rest of the source chain, selected 110-path IFC review and original native and browser gates remain part of the launch.

The repaired source run `20270101T115020337Z-989-twkiah` is live. Both canonical lease records identify its coordinator PID 1006. Its actual child invocation carries the repaired review. `20270101T115038511Z-1293-bpxi4c` confirmed that custody. The source must still finish Cargo closure, then produce the sealed candidate, automated and visual acceptance evidence before Pages installation.

## Checks

- `20270101T115013535Z-844-2fkvol` passed 28 activation, custody, historical-selector, manifest, and lock-planning tests.
- The previous full suite had 464 passes and one browser capsule test timed out while the memory guard suspended the Bun worker. The exact timed-out test passed in 417 ms on isolated retry `20270101T114127388Z-90406-fp3fje`.
- The production Pages checkout has no artifact or installation from the repaired source yet.

Final focused verification 20270101T115227592Z-3574-ynmr8s passed 29 tests across six suites. The disposable installer passed again in 20270101T115157638Z-2709-r75xk7. The actual repaired run refreshed its source overlay and entered Cargo workspace discovery. The Pages checkout was clean in 20270101T115157632Z-2710-rsf1r0, with its prior release descriptor SHA-256 4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a. The [host service audit](bim-host-pressure-services-1151.md) found the nine granted interactive services still had live owners.
