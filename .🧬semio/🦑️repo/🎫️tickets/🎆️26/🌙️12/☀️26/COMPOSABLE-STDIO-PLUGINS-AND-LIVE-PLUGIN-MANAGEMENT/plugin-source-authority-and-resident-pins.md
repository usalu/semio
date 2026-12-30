# Browser source capability and resident dependency pins

The Browser WGPU deployment supplies a Store capability before the Worker boots. A deliberately static host can load and reload groups of bundled plugins without contacting a Store. A Store-enabled deployment retains its configured authority after a failed first read. Before an unscoped tag operation publishes, the Shell obtains a fresh Store projection even if discovery has never succeeded. A changed tag membership refuses publication and makes the fresh grouping available. Hub-scoped work retains its own admission. The browser settings and exact Worker bridge now expose the bundled replacement path that was already present.

Single Browser WGPU replacement validates the complete planned resident manifest graph before publication. Direct browser Store install and uninstall recovery also use the existing staged manifest and exact-owner guard before replacing a live owner. An incompatible staged package preserves the live predecessor. A failed first install still produces a failed inventory row.

Native direct Store installs now enter detached guarded catalogue admission, pin the returned record against the Store, and validate the full resulting resident graph both before and after detaching. If admission refuses, the live predecessor stays active while the already advanced Store pointer remains current. Automatic refresh encounters the same graph guard. See [native direct extension admission](native-direct-extension-admission.md).

## Verification

- Nine portable capability scenarios passed against SQLite and the production Worker capability expressions. The static bundled case failed before the change. Receipt `20261227T122517997Z-90232-f1vwj4`.
- Three neutral resident-pin cases matched semver. Rust source parsing checked full-graph validation before single replacement and the direct guarded Store path. Receipts `20261227T122751014Z-6894-dj93qa` and `20261227T122751042Z-6895-7gddij`.
- The Worker Chromium fixture built the declared package, exercised active owner protection, exact group publication, held descriptor cancellation, and cross-tab Store convergence. It did not execute a guest. Receipt `20261227T122814559Z-9275-a1v92d`, worker SHA-256 `66f2652d6cfa842066caa13752a5d648379de2475a1986deea341c39e0f7599b`.
- The managed browser closure refresh included the new deployment capability module in both declarations. Receipt `20261227T122803428Z-7923-e2gssd`.

The managed native and Wasm compilation, descriptor publication, and full mounted Play and Hub verification remain queued. The Rust source results do not establish compiled settlement behavior.

The local Wasm job, release follower, descriptor publisher, and managed validation handles were confirmed live. The fleet host sample showed available machines, but exact readiness checks reported an expired loop or setup compilation failure on two hosted candidates. The remaining four readiness checks could not read the fleet store. The existing managed fallback remains queued for memory admission.

The next Browser WGPU unload gap is limited to known selected owners whose installation is pending or absent. The current Shell plan filters them out before asking the Worker to retire the group. A later automatic Store refresh can mount them because no manual suppression was recorded. The [unload audit](native-store-group-integration.md) identifies the affected paths and existing atomic withdrawal primitives.
