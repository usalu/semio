# Browser Export Request Attribution

Chromium ran the Layout demo with the baseline component `dd6be902152fa827d3b0c98a3cd6d5d4c0139d525e95345bb71704cc91bab7e5` and the refreshed shard support. The activation owner bound the baseline module and current support into a new receipt. All three Wasm cores, the bridge, and the descriptor matched the publication over HTTP before the test.

| Export | Download | Actor turn receipts | All receipts | Work attributed to turns | Slowest observed turn |
| --- | ---: | ---: | ---: | ---: | ---: |
| SVG | 38.996 s | 8,441 | 8,479 | 8,604,934 of 8,606,112 | 4,868 ms |
| PNG | 128.517 s | 27,296 | 27,296 | 20,957,314 of 20,957,314 | 4,962 ms |

Of the remaining SVG receipts, 12 were associated with job start, 18 with job step, and eight had overlapping requests for the same actor. The only three completed steps took at most 9.4 ms. PNG sent no job starts or steps. Its 263 segmented download reads returned without original turn receipts. Receipt attribution uses the unique outstanding request for the same worker object, actor and generation when the request declares one. The browser reported zero worker and renderer errors.

JSDOM and Sharp independently checked the SVG and its rendered pixels. Sharp decoded the PNG and verified varied pixels. Both exports are 400 by 500. The SVG is 9,412 bytes and the PNG is 803,063 bytes. The browser run `20261209T234405818Z-96915-2ld113` saved both downloads and structured results in `🗑️generated/baseline-layout-perf`.

The timing window includes all activity on the observed actor, so this evidence does not assign individual work units to a named operation or distinguish rendering, export encoding, and retirement within an actor turn. Browser and native compilation overlapped on the host. The request counts nevertheless identify actor turns as the next place to measure responsiveness and show why the reserved job cancel control alone cannot stop the long PNG export.
