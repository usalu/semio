# Retained Hub Overlay Preflight

The exact retained Hub route now runs the existing authenticated overlay preflight before materializing its private copy. The Hub request parser must accept the request and its source cut digest must match the held cut. The existing overlay verification after copy remains in place, and the cut is released if preflight refuses.

The targeted Bun test passed both success and refusal cases against a language-neutral event fixture, with SQLite independently checking whether copying is reached. The preflight now streams receipt rows using the checkout owner's UTF-8 parser, hashes exact bytes incrementally, preserves the size bound and verifies the digest; it retains bounded link batches, progress and cancellation. A second targeted test passed for split UTF-8, digest, byte bounds and cancellation. The additional preflight remains restricted to the exact retained Hub request.
