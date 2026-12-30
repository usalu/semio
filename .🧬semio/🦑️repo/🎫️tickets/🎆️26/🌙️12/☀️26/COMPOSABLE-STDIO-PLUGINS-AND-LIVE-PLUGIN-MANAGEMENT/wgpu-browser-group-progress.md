# Browser WGPU group preparation progress

The browser worker now reports how many plugins it has finished preparing and how many it currently plans to prepare. Required prerequisites extend the total as their descriptors are read. Resident prerequisites do not add work. The shell reads progress for its exact active operation, uses the existing progress band and accessibility node, and repaints on a changed count.

Each candidate now gets the previous 30-second budget independently. The whole operation still has its original cancellation owner. Scoped final validation and grant acquisition have separate deadlines. A timed-out candidate stops the operation, discards staged candidates, and disposes any late completion while the predecessors stay resident. The final publication remains one synchronous commit of the admitted closure.

The twelve authored Bun tests passed with 56 assertions after the new cases reproduced the missing progress and independent deadline before the fix. SQLite independently checked both progress vectors. The actual extracted worker and host route passed exact-operation progress, grant expiration, cancellation, and synchronous publication. The existing grant-custody and Rust source proofs passed. The managed Browser Wasm compile and mounted UI remain unverified.
