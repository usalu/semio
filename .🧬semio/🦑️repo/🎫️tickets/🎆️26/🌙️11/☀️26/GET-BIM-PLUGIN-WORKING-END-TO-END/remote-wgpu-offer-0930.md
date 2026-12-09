# Remote WGPU Offer At 09:30 UTC

One paired repo fleet and scheduler sample found `g1-m06` fresh ready (readiness age 0 seconds, memory age 3 seconds and 7,251 MB available); the scheduler reported it idle, not draining and with boolean headroom. It is not the local `g1-m15` host. Based on that point-in-time evidence, the one authorized offer used `repo fleet run --on=g1-m06 --platform=darwin-arm64 --capability=test --headroom=4096 --memory=3072 --seconds=1800 test-file` with the existing native WGPU renderer `🚪️native-io/🎟️source/🧪️tests/🦀️.rs`.

Run `20261209T093006154Z-2066-mlt7d2` returned exit 2. Its output first said the offer was accepted by `g1-m06`, then reported `declined (refused; execution: no-idle-machine)` and worker detail `not-ready`. No native test assertions or source-matched verdict were reported. Boolean headroom and the fresh ready row did not guarantee operation admission. No local fallback or duplicate offer was made.
