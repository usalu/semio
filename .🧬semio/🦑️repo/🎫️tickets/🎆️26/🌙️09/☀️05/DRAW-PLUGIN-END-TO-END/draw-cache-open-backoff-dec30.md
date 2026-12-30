# Draw startup shares a slow cache probe

The service worker used to open CacheStorage separately for each foreground asset. When the browser's storage subsystem stalled, concurrent assets started duplicate probes, and a chain of online asset requests could each wait through a fresh timeout.

The worker now shares one pending cache open across requests. If that operation times out after three seconds, online requests can proceed with digest-verified responses during a short recovery window. When the browser reports that it is offline, the worker can try the cache immediately. A successful probe clears the recovery window. Open refusals, asset integrity, and cache write handling continue through the existing paths.

- Before the change two concurrent startup assets issued two cache opens. Red run `20261230T044449383Z-79148-ghqzeg`.
- Independent Node ran both clock-controlled cases. One probe covers concurrent requests, the next online asset avoids a second delay, and recovered cache lookups work after expiry or immediately when the browser reports offline. Run `20261230T044543950Z-13137-9rg1dr`.
- All 182 Bun startup and worker tests passed. The staged Vite release fixture passed release identity, digest-pinned promotion, installed-byte verification and packaged boot/worker recovery. Runs `20261230T044543954Z-13135-glfkw6` and `20261230T044543943Z-13136-dlvb4l`.
- The production Draw build and browser remain in admission. No real-device startup benchmark was measured.

The online cooldown now covers a refused cache open as well as a stalled one. Sequential Draw asset requests can keep using digest-verified network responses while storage access is denied, without immediately reopening CacheStorage for each asset. The original cooldown still expires after three seconds, and a request that knows it is offline can probe immediately. A controlled browser-style SecurityError reproduced the duplicated opens in `20261230T051437281Z-41121-pq6lu7`; both refused cases and both stall cases passed in `20261230T051446475Z-54337-va3yug`. The expanded boot and worker suite passed 196 of 196 in `20261230T051446474Z-54336-1gumq8`, and the separately staged fixture passed in `20261230T051446465Z-54338-3n9yor`. These counts establish avoided calls, with native Draw startup timing still unmeasured on a fresh release.
