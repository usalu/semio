# Stage lock workspace membership

Stage lock missed workspace members whose glob contained a filename prefix, more than one variable directory segment, or a character class. The lock checker had a second copy of the same first-asterisk expansion. Both now share a Cargo membership reader backed by the existing runtime glob interface. Stage planning matches its available overlay inventory, and the standalone lock checker expands the same patterns over physical files. Selected manifest paths remain inside the repository and reject symlink ancestry.

Pinned Cargo metadata showed that `workspace.exclude` uses literal paths, including descendants. A literal member declaration takes precedence over a matching exclusion, while a glob-discovered member under a literal excluded directory is omitted. Wildcard-looking exclusion strings remain literal. Four neutral cases compare both Stage scan modes with pinned Cargo metadata. The old implementation failed the new membership comparisons.

A real Stage lock fixture edited an affixed-wildcard member from 0.1.0 to 0.2.0. The Stage implementation invoked offline Cargo, which regenerated the correct lock without the excluded package. The staged lock held the new package version and the live lock stayed byte-identical. The test substitutes only the small private overlay constructor and Cargo-process ports from the maintained Stage suite. The executable is the pinned real Cargo. The full Stage lock suite returned 12 passes and 71 assertions. The adjacent lock checker suite passed 3 tests and 123 assertions.

[Changed inputs](stage-lock-membership-materials.txt) · [Prior regression](🗑️generated/routes/stage-lock-members-red.log) · [Cargo comparison and real lock regeneration](🗑️generated/routes/stage-lock-members-final.log)
