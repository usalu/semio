# Candidate watcher follows the repository run

The previous watcher depended on live output in the shared ticket. That directory disappeared during the earlier browser run, and the previous Rel29 command terminated before creating its static seal.

The Rel41 watcher now reads a bounded repository run header, then follows the corresponding machine-local run record. The record must match the exact repository launcher, release and site names. The watcher retains the run ID across loss of the shared log and waits through an incomplete record. A terminal record without a verified seal stops the watcher before any browser jobs start. Launching browser acceptance still requires the immutable seal, capture and core proof.

The unrelated-launcher control first failed with the path-suffix check and passed after launcher routing became exact. Nine controls passed, including SQLite status comparisons and a subprocess that observed exit code 17 without starting browser jobs (`20261228T053433345Z-98107-xpivjh`). The 25 static plan controls passed independently (`20261228T053346955Z-93819-bfkq3h`). The live observer found the still-running Rel41 record (`20261228T045132880Z-72645-tvx77f`), and the previous watcher was stopped before replacing it. The release builder was left running with the same identity and output directory.
