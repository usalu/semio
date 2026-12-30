# Foreground eviction readiness

The active worker broadcasts a scoped cache-miss notice after observing a missing foreground asset; the page invalidates offline readiness only for its current controller. Concurrent notices share a pending broadcast and cache hits take no new notification path. A miss increments an epoch so a refill that overlapped the miss cannot announce readiness, including when its client lookup was already pending. Revalidation remains on the normal online or controller-change path; silent eviction is unknown until observed.

Test-first regressions failed for the missing notice, launcher invalidation, and a delayed ready racing a miss. The combined staged worker and boot suites passed 43 tests, including a failed 503 repair, coalescing, a hot cache hit, and the readiness race.

An already requested background refill now retries once if a foreground miss invalidates its ready broadcast. A clean second pass can confirm readiness; another miss or a fill error stops the operation. No new refill starts solely from a foreground miss. Test-first delayed-client coverage confirmed the previous single-pass failure; the combined suites passed 45 tests after the change.
