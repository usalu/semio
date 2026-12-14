# Sourcing Cut Keeper CPU

The released ticket keeper used 94.9% of one CPU core after more than 50 accumulated CPU minutes. The shell parent used less than one second. A bounded two-second controlled repro of the same scoped checkout lease on pinned Bun 1.4.2 used 2,190,008 µs of CPU while only waiting for an abort signal. A minimal signal-only wait with no repository lease also used 2,011,648 µs, isolating the behavior from checkout custody. The same genuine scoped checkout read with a referenced timer used 6,271 µs over the same signal delay and released normally. Runs `20261212T152255527Z-6275-dvt4ms` and `20261212T152320710Z-6764-yql5ob`.

The diagnostic keeper is stopped. Its input script now has a referenced idle timer cleared at scope exit, so a future long-lived evidence holder leaves the core available. The retained physical cut remained present at the immediate release check. No app acceptance launched from it.
