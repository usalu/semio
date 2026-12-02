# Parent memory grant smaller than one unit: root cause and fix

## Failure
`repo run semio-hub-bim-component:component` died at the very end at `semio_plugin_actor_input_wire (wasm32-wasip2)`: "compiler needs an estimated 2660 MiB but its parent memory grant allows 2492 MiB". Seven `semio_s_artifact_stdio_ifc*_catalog_*` units died the same way in earlier attempts (estimates 2867 to 3826 MiB, same 2492 MiB grant).

## Root cause
The refusal is `startAdmissionBrokerV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`: with a parent allowance and NO growth port, a unit whose estimate exceeds the allowance is refused with `parent-memory` (explicit contract, test "without a port ... the broker keeps refusing"). With a growth port the same unit gets a supplementary booking from the host gate, waits at most the growth wait, and then runs alone; `beyond-host` / `no-host-fits` stay real refusals decided by `decideGrantGrowthV1` against the host and fleet facts.

The component pass (`🧩️component-pass/🟦️.ts`, `runNativeBuildDriverV1`) started that broker with `growth: serialCompilerGrowth`, which only exists for the one-pass, one-slot "serial" mode. In every other mode (this build: several passes) the broker got no growth port. The pass-level `ParentComponentMemoryV1` only sizes the grant from the peak of the pass finals (`componentPassPeakMegabytesV1`), never from the library units that cargo compiles inside the pass. So the grant stayed 2492 MiB and the first library unit above it failed the whole task, hours in. The grant was never able to grow for unit-level needs in this mode, no log line `[admission] ... asking the host to grow the grant` appears anywhere in `guest-component2.log`.

## The 2660 MiB estimate is not inflated by today's key changes
- `unitProfileIdentityV1` (offload profile) and `unitCeilingKeyV1` (unit-cache script) feed the warden thread verdict and the ceiling report, not the broker. The broker keys history with `unitKeyV1` (`package@crate|target|profile|crate-types`), unchanged.
- `components/build-telemetry/units.jsonl` holds two measured records of `semio-plugin-actor-input-wire@...|wasm32-wasip2|prototype|lib`: 2350 MiB and 1598 MiB (627 lines). 2660 = 1.15 headroom x p95 of the window, i.e. real measured evidence. The same crate is only about 1 GiB on host. So the estimate is faithful to what the machine measured; it is large because of that wasm-lib measurement, and the right response is growth, not trimming it.

## Fix
`🧩️component-pass/🟦️.ts`
- New option `unitGrowth` (a `GrantGrowthPortV1`).
- The broker now always gets a growth port when a verified parent allowance exists: `serialCompilerGrowth ?? unitGrowth ?? createGrantGrowthPortV1({environment})` (from the host-capacity module, loaded lazily like the existing pass-level growth). A unit above the grant now asks the host gate for the difference (bounded wait, cancellable, bilingual progress lines); if the gate does not grant in time it runs alone beside the grant (existing serial rescue); only a unit this host can never hold is queued for a bigger machine (`beyond-host`) and only a unit no fleet machine holds is refused (`no-host-fits`).
- Without a parent allowance (no grant at all) nothing changes.

The broker itself is unchanged on purpose: its documented contracts (refuse with no port, refuse on unknown host facts, `beyond-host` only when the host cannot hold the unit) stay intact and are covered by `🎟️admission/🧪️tests/📈️growth/🟦️.ts` and `🪆️parent/🟦️.ts`.

## Changed files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎭️stub/🟦️.ts` (stub mode `unit-grant` shares the broker-admission branch of `fleet-fallback`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🎟️parent/🟦️.ts` (new regression test: a cold component final of about 6 GiB under a 2048 MiB grant in a shared pass asks the injected growth port for the difference and gets a queued verdict, not `refused parent-memory`)

No Rust change: the Rust client only decodes the refusal; the refusal logic is TypeScript.

## Tests
See the results line appended below by the run.

`repo test-file` on `component-pass/tests/parent`: 4 pass, 0 fail (the three existing tests plus the new regression test; 659 s wall, mostly queueing behind other work on the host gate). The broker and its admission tests are unchanged, so they were not re-run. No Rust change, so no cargo tests.

Note for the coordinator: the earlier `semio_s_artifact_stdio_*` refusals had the same cause; the next full run should print `[admission] ... asking the host to grow the grant` lines for units above 2492 MiB.

## Addendum: `repo cargo ... test` (lifecycle-stall-4.log)
The cargo launcher already passed a growth port, so the missing-port flaw was not the cause there. The log shows the grant grew ("asking the host to grow the grant by 180 MB" at grant 4808 MB, then "the memory grant grew to 4988 MB"), and the unit was still refused with "grant allows 2818 MiB".

Root cause: the parent grant is shared by all units of one broker. Growth is requested as a difference against the grant at ask time (4808 MB). While `wall_layout` waited 32 s, a sibling unit that had grown the grant finished and `giveBackGrowth` subtracted its extra (grant fell to 2818 MB). The late grant then added only 180 MB (2998 MB), far below the 4988 MB need, and the unit was refused as `parent-memory` although the host had just granted it memory.

Fix, `🎟️admission/🟦️.ts`:
- Growth is a loop (`growthRounds` = 8): after each granted growth the unit's need is checked against the live grant again and growth is asked for again when the grant shrank meanwhile. Extras accumulate in one release. The loop runs before and after the overhead-growth step.
- A growth that stays short after the rounds ends as a waited `parent-memory` outcome, which takes the existing alone-on-host rescue (`serial`) instead of a refusal.
- A refusal returned after a partial growth gives that booking back (it used to leak).

Centralization: new `grantGrowthPortV1(environment)` in the admission module (re-exported by the package entry) is the one way to build the default port. Both broker start sites use it: the cargo launcher (`🚪️launcher/🟦️.ts`) and the component pass (`🧩️component-pass/🟦️.ts`, which keeps `serialCompilerGrowth` / `unitGrowth` as overrides). A structural test fails when a site that starts a broker has no growth port. These are the only two `startAdmissionBrokerV1` call sites in the repo; the broker's no-port refusal stays as a documented contract for direct users and tests.

Tests (`repo test-file`): admission growth 12 pass (new: grant shrank while waiting is grown again and not refused; new: both start sites wire a growth port), admission parent 6 pass, component-pass parent 4 pass.

Changed files (addendum):
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/📈️growth/🟦️.ts`
