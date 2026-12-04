# Flow Broker Retry and Reuse

## Current run

The active `wSiG8uz` Flow prerequisite logged build lane `p4583ba` and private Cargo target `.cache/b/r/m/cargo/release/captures/wasm-cargo-z9TXcO`. The browser WASM producer creates a unique Cargo and package capture for each attempt, holds the issued compiler and source owners during production, and removes both captures in its `finally` on success or failure. A normal cancellation therefore does not leave a selectable persistent Cargo target for the next run. Do not copy, rename, access after owner retirement or rebind these captures. A separate pooled build lane exists, but its selection and fingerprints do not establish a supported restart against the deleted private target.

## Existing unit-cache evidence

The outer build wrapper used unit-cache lane `g` during this Flow invocation even though the nested browser provider requests `unitCache:false`. In the 1,300-second event window ending at the current Flow final, lane `g` recorded 790 successful `publish` events, 113 `hit` events, 34 build-script publishes and four bypasses. Restricting events by names seen in Flow Cargo compiling lines gives 783 publishes and 83 hits. These are counts of events correlated by time and crate name, not authenticated proof of ownership by this job; simultaneous builds and same-named host/target units can overlap. They do not guarantee 783 or 900 reusable units.

A normally admitted retry can query the existing unit cache. Reuse requires its usual exact key and verification of compiler/toolchain, normalized arguments and roots, source inputs, externs and relevant environment. Different source capture, dependencies, profile or compiler flags may invalidate a hit. Broker-only scheduling changes should preserve the compiler recipe if implemented that way, but the next run must measure actual local/fleet hit, miss and broker-replay events and source/producer custody. The remote-skip event for the current final reports that its remote tier is down, so remote availability must not be assumed.

## Broker and safe recovery

The component driver registers each job profile once in its own broker process. `registerPass` is an in-process closure; the broker wire operations have no pass registration operation. The already-running sealed driver cannot adopt a changed profile registration through an ordinary external API. Do not mutate its socket, in-memory state, parent broker or ownership.

Let the original invocation unwind normally, including child, source capture and lease retirement. After the broker repair is landed and verified, start a new normal repository build so it captures fresh source and tooling and issues new compiler, storage and lease authority. Verify the actual registered Flow profile, compare the emitted Cargo selectors and native compiler arguments, and then count observed cache reuse. Do not promise reuse until keys and verified events establish it. No build, broker change or capture mutation was performed in this audit.
