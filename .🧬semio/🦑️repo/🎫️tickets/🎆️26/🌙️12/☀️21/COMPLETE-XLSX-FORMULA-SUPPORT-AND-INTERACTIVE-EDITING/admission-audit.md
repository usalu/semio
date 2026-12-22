# Admission Audit

At the later sample, `repo capacity status` showed PID 15771 holding one 2048 MB tooling freshness grant, 519 MB observed; the 986 MB request was a separate waiting PID 18972. Five requests waited with 1975 MB negative spare, including a Cargo request waiting about 10650 seconds. This sample no longer shows the initially reported outer grant plus nested waiter, so it does not establish duplicate reservations.

The owning implementation is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`. Its `withSealedPromotionCapacityV1` retains a managed reservation and upgrades it through `upgradeBuildCapacityV1` when promotion becomes due, releasing it in `finally`. Its inherited-grant branch similarly declares and upgrades the enclosing reservation. No needless second child grant or safe narrow fix was verified from the current sample. No process was stopped.
