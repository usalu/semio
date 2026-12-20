# Repo Install Promotion

The sealed promotion protocol serializes each entry under its promotion lock. A current-tree command waits only its configured bound and does not join an in-flight promotion; busy fallback can adopt a published green generation from the newest sound snapshot and does not compile. A later current-tree invocation retries promotion after the guard clears; publication still requires a successful capture, parse and boot, and a live tree that remains coherent. This audit did not establish the identity or liveness of the current lock holder, so `busy` alone is not evidence of a stale owner. No safe immediate intervention was verified.

Sources: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`, `🚦️trampoline/🟦️.ts`, and `🧪️tests/🛫️single-flight/🟦️.ts`.
