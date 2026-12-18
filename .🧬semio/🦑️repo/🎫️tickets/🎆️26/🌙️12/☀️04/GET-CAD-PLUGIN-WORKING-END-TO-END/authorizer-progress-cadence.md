# Authorizer compiler progress cadence

Authorizer compiler onLoad used to publish every source path. The schema now declares a 1,000 ms minimum interval for aggregate loaded-file progress. The first file and successful final completion are always reported; each file still checks cancellation and yields through its existing control. Publication, yield and final-report failures propagate to the compiler caller.

The exact production cadence helper ran in a Node VM for the neutral fixture and produced 1, 4, 5, final 5 while yielding all five files; cancellation and publication/yield/final failure preserved their original errors. An independent SQLite recursive oracle matched the fixture. The Bun regression is written but was not run during the active CAD task. No running process was changed.
