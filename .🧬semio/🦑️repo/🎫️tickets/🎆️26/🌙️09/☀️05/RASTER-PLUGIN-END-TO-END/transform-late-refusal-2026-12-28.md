# Free Transform late refusal

A delayed refusal or supersession of a submitted Free Transform could call `cancel()` after the user had already started a newer keyboard transform. That reset the newer draft to identity; pressing Enter then sent nothing. The mounted regression establishes this exact sequence against the real `TransformOverlay`: initial translation, Enter, a second translation, then refusal of the first command. Before the fix run `20261228T133423842Z-23305-quhfsb` failed because the second Enter produced only one dispatch instead of two.

The transform submission now retains the exact submitted state identity. On an unsuccessful result it resets the preview only if that state is still current, while preserving the existing localized refusal announcement. An intervening new draft or subject state remains owned by its current user interaction. This also covers a rejected promise. The original behavior for a refusal with no newer draft remains: the refused preview is cancelled and a subsequent user edit can be submitted.

The language-neutral cases are `🖌️Paint2dHost/✍️editing/🔄️transform/🧪️tests/⏪️late-refusal/🔣️.json`; the mounted test beside them uses JSDOM/React Testing Library and the independent `gl-matrix` translation oracle. It covers late refusal, supersession, rejected promise and success, plus refusal while the submitted state still owns the draft. Focused run `20261228T133551789Z-31517-362f8z`: 5 passed. Command:

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/transform-refusal.vitest.config.ts
```

Only live `🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`, the two test files and this ticket’s config/note changed. No B/Pages synchronization, browser or heavy build was run. This is a mounted host regression; no packed-browser claim is made.

The frozen successor received only the submission callback change and its two tests. Its distinct preview decoding code was preserved. The five mounted cases also passed in the frozen tree in `20261228T133643974Z-36818-9t88a0`.
