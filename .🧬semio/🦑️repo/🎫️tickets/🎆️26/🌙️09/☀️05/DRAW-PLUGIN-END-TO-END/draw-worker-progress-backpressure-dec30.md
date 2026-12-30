# Draw worker progress under slow tab discovery

The first-install worker used to await browser tab discovery before opening the content cache or fetching a release asset. Refill also chained a fresh tab discovery for every progress milestone. Slow discovery deferred the first transfer and queued later notices behind work that had already completed.

Installation now starts verification and cache writes alongside tab discovery. It retains the latest byte count for tabs discovered after transfer begins and suppresses that pending update if installation fails. Refill keeps one outstanding progress message with its latest byte count while preserving started → progress → ready order. Before sending a queued advisory it checks that the refill is still active.

- Before the change the install test failed with its client discovery paused, even though its cache and transfer were available. Run `20261230T041144382Z-38987-f38yzu`.
- Before the change the 64-milestone refill made 66 discovery calls. The same fixture now makes three and reports the final byte count before ready. Red run `20261230T041305335Z-81345-3mnrfx`.
- Cancellation during delivery now discards the queued progress and skips extra discovery for ready and stopped notices. Initial install cancellation after a verified write still rejects installation. Red runs `20261230T041404044Z-14193-yen6pv` and `20261230T041503746Z-44945-pwiy1b`.
- The full Bun startup and worker suites passed 163 tests. Independent Node test and VM execution passed all 12 advisory cases. Runs `20261230T041513824Z-51303-0q9yaj` and `20261230T041513820Z-51302-owq3bp`.
- The synthetic Vite-built release passed exact worker identity, staging, digest-pinned promotion, installed-byte verification and packaged worker checks. Run `20261230T041513815Z-51301-ae1da4`. The real Draw build and browser run remain queued for host recovery. The Pages repository still contains its previous build.
