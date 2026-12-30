# Text composition ownership on close and republish

The canvas Text textarea buffers IME composition without dispatching partial input. When the editor unmounted before `compositionend`, its cleanup committed the session’s old value instead of the visible draft. The new neutral `unmount` row in the existing composition fixture reproduced this in mounted run `20261228T133905518Z-40801-5icogi`: the only event committed `Before ` instead of `Before 漢字`. Similarly, replacing the overlay, withdrawing it or publishing its closing flag committed the old value (three mounted reds in `20261228T134015084Z-43669-zeojz4`). Republishing the same revision with changed presentation reset the composing field itself (mounted red `20261228T134057768Z-46373-djcjcl`).

`🖌️Paint2dHost/🔤️text-editor/🟦️.tsx` now keeps the current local draft in a ref. Before a publication closes or replaces that session, and when its component unmounts, it passes the draft through the existing `TextOverlaySession.input` validation and then follows the existing commit path. Same-session, same-revision republishing preserves a composition in progress; an explicit newer revision remains authoritative. Composition remains unreported until its normal end or a closing boundary. A cancelled session stays cancelled; an over-limit composing value is refused and only the prior admitted value is committed.

The existing neutral JSON fixture now includes the four closing paths. Mounted tests also cover an echoed presentation update, newer authoritative revision, Strict Mode effect replay, refusal against a UTF-8 byte limit and no commit after Escape. The independent Node `Buffer.byteLength` checks the limit and React Testing Library/JSDOM drive the mounted input. Existing tool-key and clipboard ownership tests were rerun. Run `20261228T134236045Z-53261-k5b123`: 4 test files, 20 tests passed.

```sh
SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/text-composition.vitest.config.ts
```

Live source and its existing composition fixture/test changed; no B, Pages, browser or heavy build was touched. JSDOM models the composition events; a real platform IME and packed browser were not exercised.

The reviewed IME hunks and composition fixture were mirrored into the frozen successor. Its 14 available focused cases passed in 20261228T134351418Z-66821-yev4qf. The frozen tree does not carry the separate live text Clipboard test directory. The complete live focused run above covered 20 cases.
