# Archive Load Parent Wiring

The stock Note build captured a five-argument call before the staging owner added optional parent pages. On inspection, the shared live `plugin-app-impl` source already had the corresponding concurrent correction: ordinary load and merge pass `None`, while the command load passes `Some(pages)`. The staging owner validates and transfers those actual pages for the command path, preserving their custody.

Added a focused Bun regression that checks all three wrapper calls against an independent SQLite routing oracle. The repository-pinned Bun run passed one test and six assertions. No production source was changed in this follow-up, and the captured Note source was not modified; a fresh actual Note compile remains necessary.
