# Task: React paint host never keeps a preview of a lost stroke

## Contract
Read "A preview never outlives its stroke" in `design-image-content-publication-2026-12-23.md` (this folder). The guest half and the native wgpu half are written (not compiled or run in Rust). `documentSyncJson` of a Composite surface now has `session` beside `presses`, and `presses[layerId]` may have `failed: string[]`.

## Rules
Implement host rules 1 to 6 of that section. `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing`.
- `failed` is "pending" for the preview ledger; only rules 2 and 3 act on it.
- Send again with the press unchanged: `gesture` on `paintStroke`, `press` otherwise; never with `phase`.
- Never send again while a stroke is in flight (it would interrupt it).
- A changed `session` is handled before the same publication's `presses`.
- The notice uses the shell's transient notice and the existing localisation of the host, EN and DE, no default language.
- A dispatch whose promise rejects (deciding edits only) is a failure like rule 2: send again once, a second rejection drops the preview and counts as lost. A rejection while the second send is still queued changes nothing (`Resends::rejected`).

## Files
- `P/📌️held-previews/🟦️.ts`: `failed` in `PressLedger`, `session` handling (`restart`), lost count.
- A sibling `P/📮️resend/🟦️.ts`: twin of `🧰️framework/🔨️modules/🗺️surface/🎨️paint/✍️gesture/📮️resend/🦀️.rs`.
- `P/🟦️.tsx` or its caller: remember dispatched edits, send again, show the notice.

## Tests
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/📌️held-previews/🔣️.json`, member `lost`: each step is `paint` (index into `host.strokes`), `brush` (new size), `reject` (stroke index whose dispatch is turned down) or `publication` (stroke indexes per list, plus `session`); `held`, `resent` (stroke indexes) and `lost` (count since the previous step) are expected. When `applied` is not empty the layer's picture is renamed but not delivered. The Rust replay is `🧪️tests/🔬️unit/📌️held-previews/🦀️.rs`.
- Replay them in `🧪️tests/📌️held-previews/🟦️.ts`; join streamed ticks and commit and check the joined points with lodash `flatten`.
- Run: `~/Library/Caches/semio/runtimes/bun/*/bun test ./🟦️.ts` in that folder.
