# Grant Expiry Oracle

The expired-booking oracle expected the host ceiling as the measured demand. The actual demand is the measured 4,490 MiB peak with 125% headroom, rounded up to 5,613 MiB. Both expiry cases failed before the change because the oracle expected 6,553 MiB and, for the changed case, 5,900 MiB.

The independent Python oracle now derives the host-capped growth demand and independently calculates the booked component with its service limit and margin. The unchanged case asks for 5,613 MiB once. The changed case supplies a separate 6,000 MiB learned peak after the first worker, so its first booking reaches the 6,553 MiB host cap; after expiry the 5,464 MiB service limit less the 64 MiB margin bounds the booked component to 5,400 MiB, and the 5,613 MiB growth demand wins. The two actual bookings therefore differ and each receives its own 30 ms wait before run-alone. Merely lowering the service limit in the original unlearned fixture cannot distinguish the bookings, because the growth demand overrides both.

The test also checks the configured growth headroom and the elapsed expiry durations, while retaining the original run-alone and returned-graph assertions. The isolated pinned Bun run passed the complete grant-floor file: 13 tests, 130 assertions. No production code or compiler build changed.

Files: `🏗️build/🏡️resident/🧪️tests/🧷️grant-floor/📋️cases.json`, `🐍️oracle.py`, and `🟦️.ts` under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.
