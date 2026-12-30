# Preview scrub announcements

The After canvas retains a polite text node from initial render. Its value is captured only when a scrub changes the selected step, in the current locale, so progress and property updates do not alter the announcement. The existing step and property summaries remain ordinary navigable text. React hides the announcement visually by its stable node key; the retained accessibility liveness reaches the React DOM through the existing interpreter. Other retained renderers may display the additional readout: the contract has no visually-hidden semantic.

The neutral fixture exercises previous, explicit zero, an unchanged boundary, and latest, with English and German words. The renderer test uses aria-query as an independent WAI-ARIA attribute oracle and checks the text node remains mounted across updates. The candidate smoke checks the actual exposed live text, keyboard focus after Enter at a real scrub boundary, the property summary outside live regions, and the forward step.

## Receipts and limits

- repo test-file for the renderer oracle timed out after 300 seconds without a result. No native build was started.
- Run 20261227T030357897Z-28731-h5oimj: standalone Chrome retained focus on a button disabled by Enter. The earlier bundled Chromium attempt, run 20261227T030352681Z-27175-4qkmtl, failed because the Playwright browser executable is absent.
- Run 20261227T030927617Z-10762-om94tp: aria-query reports assertive, off, and polite for aria-live; fixture contains four bilingual cases.
- Run 20261227T030952678Z-16927-512445: both changed TypeScript test files transpiled.
- The Rust fixture and full renderer oracle have not completed. The candidate browser smoke requires a fresh build; the existing Pages candidate predates this and the step-zero fix. Screen-reader speech remains unverified.

The coordinator ran the real renderer suite using the repository-managed Playwright Chromium cache. All 93 cases passed, including the retained text liveness oracle, in `20261227T031254165Z-61348-iiq7py`. Candidate and speech verification remain pending.

SQLite independently evaluated the step cursor and both localized announcement strings for all four neutral sequences (`20261227T031617229Z-13472-0xzo5x`). The six-test Rust preview rerun includes the scrub fixture and remains queued.
