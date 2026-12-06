# React Fixture Draw Evidence

The React authored-example journey requires each edit and viewer fixture to publish a nonempty renderer draw whose canvas revision equals the active surface geometry revision. The journey records these witnesses, and its acceptance classifier checks the expected role surface independently. The renderer publishes the witness from mesh and line-segment `onAfterRender` callbacks. This establishes a draw of the active scene revision, not pixel-level proof of every individual mesh.

The language-neutral `react-draw-fixture.json` cases cover matching, stale, missing and empty draws. `react-draw-fixture.test.mjs` compares the predicate with SQLite; `🔍️watch-evidence.test.mjs` checks missing and stale role witnesses. Focused repository Bun tests passed: 8 tests, 0 failures. The initial focused test failed because the predicate was absent. No browser or compiler was started.

Graph status handling remains unchanged: the available reduced node statuses do not prove which errors are intentional. The new draw gate has not yet been exercised in a live browser.
