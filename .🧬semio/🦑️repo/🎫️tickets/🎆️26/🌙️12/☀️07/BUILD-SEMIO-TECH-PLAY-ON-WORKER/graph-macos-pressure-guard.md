# Graph macOS Pressure Guard

The slice plan guard only consults kernel pressure when its tree is already above the plan limit. The independent watcher used cgroup PSI/high, or otherwise a 256 MiB available-memory floor sustained for 30 seconds; on macOS a 4–5 GiB graph tree below its limit could therefore run through kernel critical pressure until that much lower fallback floor. The macOS application-memory panel was observed, but these observations do not establish which process caused it.

The slice watcher now samples the existing macOS kernel pressure source even without cgroups. Five continuous seconds at critical trips the existing owned-slice cancellation/retry path; a transient critical, warning, unknown source, Linux PSI, event throttling and free-memory fallback retain their previous behavior. The five-second bound is declared in the resident HostPolicy schema. No signal was sent to the active graph, other applications or services; that graph retains its captured implementation.

Test-first red: `20261213T223612674Z-24923-oj974n`. Neutral timed vectors and SQLite oracle plus macOS sampler: `20261213T223757216Z-26154-jpvfzy` (2 tests, 9 assertions). Existing cgroup cases: `20261213T223751572Z-26077-pg5w8p` (13 tests, 40 assertions). Existing owned-child cancellation integration: `20261213T223708055Z-25595-mv0eag` (1 test, 7 assertions). The actual host kernel pressure source returned normal in `20261213T223717825Z-25720-6w98zr`. A broader existing available-memory suite had three expected-page mismatches in `20261213T223653673Z-25363-wthft7`; its watch cases passed, and the sampler discrepancy is independently owned.

The critical-path service integration passed `20261213T223903612Z-26900-50sv8x` (7 assertions, owned child reaped and bilingual retry response). It first exposed and then verified the new bilingual critical-pressure message. The separate vm_stat mismatches are exact fractional-MiB truncation: current capacity reducer returns whole MiB while those fixture expectations use raw page bytes.

## Files and SHA-256

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json` — `4f14c5702db35f1825347cee114da746e1f055d45c5f2f946e603412fc95be92`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/🎚️policy/🟨️.d.mts` — `e3a85317eddbbce58022a327f4edb12938965d364c15edf541cca19b260bf2ac`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🌡️pressure/🟨️.mjs` — `a4352badba8e6c439d75782086a7ef540eb1bc41e3bc7c02babf8205b8109df2`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🌡️pressure/🟨️.d.mts` — `e8a078e2c76f0c3813ba7026a3989e359bee90d6fc464bbdd763d2b21d6c4a35`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌡️pressure/🔣️critical.json` — `2592bf15ec3bd69605720f2c43b9074f315e0b2283fbc0c21899c06cfae90023`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌡️pressure/🟦️critical.test.ts` — `8fdf40816c64ffbf28e6ef88c145f0d087e55339d7e16bca9434231834df4c0e`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🛑️cancel/🟦️.ts` — `f9c1115396ef9c2951869d50792419389fa68c6cc490e4460f10a5ca4b62839e`

## Corroborated warning under load

After a real incident with kernel WARN, about 2.8 GiB available and a 6,983 MiB Graph footprint, cancellation of the owned Play job returned the host to normal. The earlier critical-only guard would not cover that observation. The pool now checks before its growth-wait early return: WARN plus measured tree above its existing plan budget plus available memory below twice its existing reserve must persist five seconds. Unknown or recovered samples reset the timer. The existing owned-worker termination and retry-later path is used; no other process is signalled. Production wiring supplies the host tree footprint observer.

Neutral SQLite vectors passed `20261213T224819016Z-33889-3c301e` (4 tests, 26 assertions). The actual service/owned-child warning integration passed `20261213T224906010Z-34362-u4s0an` (7 assertions, bilingual refusal and reaped child). The paused-growth fake worker case passed `20261213T224959237Z-34934-3lku21` (5 assertions, suspend then terminate and release). These tests do not establish that the graph fits in 16 GiB; separate authority streaming work owns peak reduction. No active service or process was changed.

### Current warning-guard files and SHA-256

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json` — `696af9371bf932a5a62bd0c1a4b75df18a8cb8f4f2a004ea9b4fa4a03c9b9206`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📨️protocol/🎚️policy/🟨️.d.mts` — `ce0fbf41b1be3075ff8bce8fc77f97fa8f59367db439837f571dfc72b8f18b13`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` — `d36e24df79fb485e91caaf82bb9fe6a3da67fce9aa1fa0f4e03af3477085a358`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🌡️pressure/🟨️.mjs` — `07e228f54c59c5f05a60622e627d75ced595cb4908ec272b9991508da69d7bb4`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🌡️pressure/🟨️.d.mts` — `471722ee3f4cb89947bc8f9fa4390bcf12ac54611fbf0b13992dc6d74a927ed8`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌡️pressure/🔣️warn-over.json` — `f3c69296cc403e4c4980184143593fdea0f8fa44d92c365786c868495cf84f0c`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌡️pressure/🟦️warn-over.test.ts` — `80df51b3565a1c1b51ca5a24f00714118a9ad659b53ba37f0da78d01792947ee`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🛑️cancel/🟦️.ts` — `9d01cce1944001d126e08efa69fc96c52ec768839931d3275cb0559dab2da5c5`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🪤️parked-worker/🟦️.ts` — `fa186d621ac20315e2c360729b965d3859633818067963c9bf26131b0d2ab2d1`
