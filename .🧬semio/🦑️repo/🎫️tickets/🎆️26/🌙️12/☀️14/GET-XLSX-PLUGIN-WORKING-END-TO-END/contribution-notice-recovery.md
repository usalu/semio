# Contribution notice recovery

The Vite build could not resolve the contribution failure notice. The replica had no deletion or conflict record, but g1-m07 held the newest peer version of `notice.ts`, SHA-256 `a3e9c28399aa00be3d42d098e8a796fbb637b85b16779bab96f81d45098a3cdb`. Its importing `contributions-refresh/🟦️.ts` matched the local caller byte for byte, SHA-256 `3faf58bb7bfcb506d0835718a3a1392f080ebfa860ef78fd1b651ea8864a685a`. The peer file was restored without modification. Other peers had older or missing versions.

A language-neutral fixture and Vitest test cover current and retired ownership, English and German notices, and guest fault identity. Executing the four cases with Node and the pinned Bun runtime passed. A recursive static scan from the caller found no missing relative imports among 453 files. The repository Bun invocation waited on capacity, so the pinned runtime was used directly for the small probe; the queued Vitest request was cancelled without a result.
