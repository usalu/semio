# Play Norm release integration

The standalone Play target still declared `test-release-norm-routes`, but its router and command class were missing. The combined release gate also inherited `NORM_ROUTE_IDS`, so a filtered diagnostic invocation could be counted as full release acceptance. The Norm route driver then failed in the offline published-asset regression because the Play module had no `installPublishedPlayRoutes` export.

- Restored the standalone script command. It derives the release configuration from the admitted caller, holds the published Play cohort, and checks its Norm component receipts against the live checkout and any command snapshot.
- The combined acceptance command requires release configuration before starting the build. Its route child always exercises the full suite. The standalone command retains route selection for diagnostics.
- Restored the shared browser adapter for published map, media and module origins. The Play fixture and Norm suite now use the same adapter.
- A CDN pathname beginning with two slashes previously changed the destination origin. The rewrite now keeps the held listener and preserves the pathname and query. The static server also rejects colon-bearing path segments and trailing dots or spaces, which can denote alternate files on Windows.

## Verification

- Release registration, selection, linking and source provenance passed 15 tests and 28 assertions in run `20261216T122632930Z-55712-cxha28`.
- The Norm browser-route suite reproduced the missing adapter in run `20261216T122717417Z-57060-vxbxha`. It passed 20 tests after repair. The 60 cases that require a published site were skipped in that focused run.
- The combined Play and Norm focused test run `20261216T123250036Z-66485-u2ohc2` passed 51 tests with zero failures and skipped 60 hosted cases. A separate headless Chrome smoke in `20261216T123450555Z-69916-bl8wdh` fetched a fixture file through the real published modules URL with the shared browser adapter.
- Initial full release run `20261216T122616691Z-55230-6jxz9g` waited for a 2,304 MB reservation and started graph planning. It was cancelled after the captured checkout was found to include an experimental evaluation change that was removed from the live tree. The replacement run `20261216T123429700Z-69392-qhqzvt` captured source `sha256:03f46cec30b7e074e0cb74c496f0f5fc789c3d05c8500eb61a649f096317e1d0`. The held Play release code and live-lane editor match the current checkout.
- No Play cohort was present in the mounted products store before the replacement run. A remote-only suite request reported `no-idle-machine`. Focused TypeScript checking captured the touched paths and waited for compiler and graph capacity before cancellation. No typecheck verdict was obtained.
- The dependency image was at 1.08 GiB free, below its 1.5 GiB hard threshold. The targeted repo collector in run `20261216T124026605Z-78332-ax0bv6` retired eligible old dependency generations. The subsequent capacity report showed 7.28 GiB free inside the dependency image and 28.59 GiB free on the host. The acceptance run remained on its captured source.
- The replacement release planner was recycled by the memory warden and resumed reading owner checkpoints. It was cancelled before compilation after the live wire repairs made its immutable source obsolete for current verification. The graph service kept its single plan on the cancelled snapshot and blocked the newer service generation. After confirming the exact held snapshot in the previous service's log, run `20261216T125535432Z-97216-tjocox` retired that previous process. The selected-owner Norm descriptor run `20261216T125319907Z-94532-2gomqu` cleared the handoff and entered normal memory admission.

## Wire verification

The final action-payload, wire-twin and projection-drift run passed all 12,319 tests with zero failures in `20261216T125924352Z-2193-b8uq3b`. This includes the live-generated EN 1998 shell assessment decoder. The DIN 18599 SQLite suite independently passed 64 document and schema cases. See [EN 1998 parity](codex-en1998-wire-parity-2026-12-16.md), [ISO 16757 parity](iso-wire-parity.md), and [component and model verification](codex-component-model-verification-2026-12-16.md).
