# Startup cache fallback

When a speculative startup cache open, read, or write fails, the launcher now stops the verified fill and starts the ordinary module import. The existing fill cancellation aborts remaining in-flight requests; user cancellation and genuine download or digest failures retain their retry behavior.

The eight-file neutral fixture reproduced eight prefetches in all three failure modes before the change. The corrected expectations are zero after open or read refusal and four already-started lanes after a write refusal; a healthy cache still fetches all eight. A simultaneous cancel and write refusal remains a cancellation. The combined boot, worker, and staged release suites passed 57 tests.
