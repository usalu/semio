# Draw verifies late control on every online startup path

Cold startup used to treat a worker that missed the startup deadline as a deliberate online-only choice. The editor would open, but even a valid late worker claim did not finish preparing the release for offline use. Leaving the cache probe, download, or browser registration also left some startup paths without a controller check after the editor mounted. A worker from a different release could take over without passing through save-gated recovery.

The startup controller now distinguishes elapsed time from the Open online button. A verified late worker claim starts background offline preparation after an automatic deadline. Choosing Open online preserves the opt-out. When the Service Worker API exists, all online startup paths verify the first claim, and a mismatched release or replacement uses the existing confirmed-save reload flow. A matching first claim leaves the mounted session open.

- Two deadline cases failed before the change, while both manual choices passed. Run `20261230T043021263Z-60054-ksdxzw`.
- Three independent exit points failed to check their first controller before the identity change. Run `20261230T043125629Z-5600-fyknkf`.
- Independent Node ran all eight focused cases. The full Bun startup and worker suite passed 175 tests. Runs `20261230T043152043Z-25063-huf0qd` and `20261230T043210564Z-38219-1lornx`.
- The synthetic Vite-built package passed release identity, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery. Run `20261230T043152033Z-25062-4umz6y` used the same production sources as the full green suite. The real browser checks and production build are still in host admission.
