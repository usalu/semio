# Colour hex draft versus late publication

A Raster colour hex field discarded a newer in-progress edit whenever its published value changed. The mounted red uses real keyboard typing: commit `#abcdef`, begin `#13579b`, then publish the earlier committed value. Run `20261228T134646599Z-75388-cpozg9` showed the field incorrectly reverting to `#abcdef`, losing the new draft.

The field now leaves a non-null draft and its validation state alone when `value` changes. An idle field continues to show the current published value; Enter or blur commits a valid draft, while Escape discards it and displays the latest publication. Invalid text remains visible with its refusal until edited or discarded. The interpreter already keys the colour row by the authored draft scope; a different target remounts the field instead of carrying the old target’s draft across. A mounted test with the real `UiDocumentStore` and `UiNodeView` checks both same-target publication and a changed binding target.

The language-neutral values are in `🗣️Interpreter/🎨️hex-field/🧪️tests/🔣️publication.json`. Three mounted cases use React Testing Library, JSDOM and third-party `@testing-library/user-event`: late acknowledgement, invalid draft/Escape, idle publication and target switch. Run `20261228T134833707Z-78366-mck9s8`: 3 passed. Command:

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/hex-publication.vitest.config.ts --maxWorkers=1
```

Only live `🗣️Interpreter/🎨️hex-field/🟦️.tsx`, the new neutral fixture and mounted test, and this ticket’s config/note were changed. No B/Pages, browser or native build was touched. This proves the mounted interpreter boundary, not a packed browser run.

The reviewed single-line fix and the same neutral mounted cases were mirrored to the frozen successor. All three passed there in 20261228T134951521Z-80866-haha8p.
