# Bounded thermal aperture bay placement

December 31, 2026 at 16:52 UTC.

Thermal precompute now counts the windows of each host in one incremental pass, then places each window in original order using the host's count and the number already attached. An existing authored opening occupies its original position in the bay order, just as it does in the shared scene. Each count turn handles one window. The same pass counts exterior fins and overhangs before reserving caster storage. It replaces the per-window allocation and whole-model scan, plus the repeated whole-model scan during backing reservation.

The same language-neutral fixture feeds direct Rust precompute and an independent Three.js and Ajv check. It interleaves windows on two hosts, with an authored opening between two parametric openings. On the first 12 m wall the parametric centers are 2 m and 10 m. On the second wall they are 3 m and 9 m. The revised neutral suite passed five tests with 142 assertions in `20261231T165012972Z-32591-pz3k62`. All six selected simulator and precompute source closures passed in `20261231T165012973Z-32594-f7f899`. The updated Rust parses and satisfies the path cap in `20261231T165039123Z-33696-5y68zy` and `20261231T165039059Z-33697-wggbmu`. The publisher check passed in `20261231T165012972Z-32592-a84qwq`.

Window placement now performs two linear model passes, before per-window geometry and solver work. Elapsed native performance and the direct precompute fixture still await Cargo. The release builder was last observed after 2,615 seconds in memory admission. [Current release status](production-readiness-current.md)
