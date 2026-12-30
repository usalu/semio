# Runnable Remodel proof of concept

Verified on December 27 at 04:28 CET, before the 14:00 deadline. The local Pages server is running at [Remodel](http://127.0.0.1:57730/), serving the prebuilt [static bundle](🗑️generated/candidate-1226-design-sources-omitted). No native build is needed to run it. The loopback server returned the exact audited entry page and packed manifest.

The audited site contains 1,195 files and 103,451,944 bytes, with no findings under the shared Pages policy. Its optimized primary WebAssembly core is 97,064,863 bytes with SHA-256 `edbddf0e81285d41cbae052e3880a3e1cdafe4e1ab81b9577676c258db98b6ea`. Chrome passed the canonical Examples round trip across English desktop and German mobile, and passed the interactive 3D model controls on the same bundle. The [browser result](🗑️generated/release-1226/design-sources-ui/overview/report.json) records the exact runtime.

Additional Chrome checks against the same served bundle passed with zero console entries. Switching from Synthetic Orbit’s 36 photos to Demo’s empty media took 14.161 seconds. Saving three photos and restoring them on reload took 9.488 seconds. New, Reopen last and Forget saved copy took 22.852 seconds. The production verification script also runs these document actions with the exact release core. [Journey details](📝️canonical-shell-coverage-priorities.md).

This is the proof of concept build with the previously optimized native core. The fresh native archive restoration, reconstructed save and export, final cross-browser release suite, and production checkout installation remain separate release checks. The production Pages checkout has not been changed.

If the local server session is recycled, rerun `repo tools exec --light bun -- <ticket>/📜️pages-server.mjs <ticket>/🗑️generated/candidate-1226-design-sources-omitted 0` from the repository root. It prints a new loopback origin.

## Verified browser views

- [Interactive 3D model](🗑️generated/release-1226/design-sources-ui/overview/shell-model-controls.png)
- [Shared Examples picker on desktop](🗑️generated/release-1226/design-sources-ui/overview/shell-canonical-examples-en-1440.png)
- [German mobile Examples picker](🗑️generated/release-1226/design-sources-ui/overview/shell-canonical-examples-de-390.png)
At 06:57 CET the serving endpoint still returned the exact candidate index. A repeated asset audit required the same `edbddf0e…` optimized core and found zero issues across 1,195 files and 103,451,944 bytes. This check covered the existing proof of concept while the separate fresh release compiled. [Asset recheck](🗑️generated/release-1226/poc-asset-recheck-0557.json).

At 13:58 CET, before the 14:00 deadline, the stable proof endpoint again returned HTTP 200 and the exact audited index SHA-256 `4b0def8034d6ff5f3ba409a8781a73be96dc5dbbfe9e8cd32f076de888fd2c2d`. This was a continuity check of the proof already verified at 04:28 CET. The independently staged release candidate also returned HTTP 200 with its different recorded hash. No files in the GitHub Pages checkout were installed. [Current release evidence](📓️retained-release-source-2026-12-27.md).
