# Retained guest target capacity

`@semio-tech/bim-plugin:guest-retained-check` is a `repo:script` target whose graph-planning reservation is distinct from the Node child executing the retained guest. The current target script creates an issued resource control, holds source and artifact custody, then runs `repo tools exec --light node` through `captureOwnedCommandV1`. A graph-prelude grant of 512 MiB does not prove 2,048 MiB for that child.

The existing first-party host RAM owner is `reserveRootCommandCapacityV1` in `🏗️build/🌡️host-capacity/🟦️.ts`. Its `megabytes`, `requireAdmission`, and `retainReservation` inputs support a separately funded 2,048 MiB target-phase request. In retained mode an inherited reservation is reused only after a live check establishes retained capacity at least as large; otherwise it obtains a distinct grant. A caller must fail closed if the returned grant/environment is absent, merge the owner-issued environment into the actual child’s environment, and release and await the owner’s `ended()` after the child and cleanup settle. The request remains additive to any existing parent grant and may queue for real headroom.

`readLiveHostCapacityReservationV1` from the process host-capacity public package checks the actual grant’s identity, liveness, boot and freshness, refuses lent or quiet grants, and returns `reservedMegabytes` and `retainReservation`; use it against the actual issued child environment and `BUILD_HOST_CAPACITY_POLICY_V1` to verify at least 2,048 MiB before spawn. Gate-off or marker-only environment is not proof. `withCompilerCapacityScopeV1` funds CPU slots and is not by itself a RAM grant.

This is source-level route guidance, not an exercised capacity receipt. No new request or process was launched.
