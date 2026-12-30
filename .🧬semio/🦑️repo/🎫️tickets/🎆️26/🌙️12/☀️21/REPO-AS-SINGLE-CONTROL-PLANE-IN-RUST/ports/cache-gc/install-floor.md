# estimates.installFloorMegabytes = 3072

Patch: `install-floor.patch` (one line in `🏗️build/🔣️policy.json`).

- History: `git log -S installFloorMegabytes -- 🏗️build/🔣️policy.json` is empty. The value was never committed; a concurrent edit dropped it from the tree (noted in the 16 Dec ticket `OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4`).
- Without it the class is sized at 31 % of the default: the present install was booked 2048 MB.
- Measured peaks of the whole install tree with one compiler unit: 2448 and 2595 MB (earlier full installs), 3060 MB (present install, `estimates-learned.json`).
- The largest repository units in `cargo-peak-hints` are about 2 GB (reactor core 2101, dashboard 1963), the median unit 629 MB.
- 3072 is the measured 3060 MB rounded up: the grant covers what the install was seen to use. A larger floor (4096) would have kept the install waiting on a loaded 16 GB Mac, where about 2.3 to 3.5 GB are spare.
- Gate test `🌡️host-capacity/🧪️tests/🟦️.ts` in a clone: 27 pass; the one failure is `run-direct`.
