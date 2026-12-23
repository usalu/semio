# Large files in the browser host (host-surfaces)

Live TypeScript only. No framework Rust was applied, nothing was built, nothing ran in a browser.

Paths below are under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements` (E).

## Route

A file above the buffered command cap (8 MiB) is now sent as natural source pages:

1. `handle.openNaturalSource` opens a fresh instance with purpose `natural-source` (declaration and extent).
2. `📚️natural-source` drives prepare, begin, the pages, complete. See "Page protocol".
3. The loaded instance goes through the usual archive, persist and publish path.

Files up to 8 MiB take the same path as before.

**Capability.** Today's guests fault an open with purpose `natural-source` when they have no paged decoder. The host takes any failed open (or a refused prepare) as "no paged source" and reports "file too large", as before. The real error is logged to the console.

**Progress and cancel.** Progress is reported every 256 KiB, then without a total while the guest decodes (or with `consumedBytes` once a guest sends it). Cancel works between any two crossings and sends the cancel control for the issued loan; `pagehide` cancels too. A file that can no longer be read ends as `file-changed` and cancels the loan.

**Usability.** The transfer holds only the fresh instance's command lane, on the `UserVisible` lane.

## Page protocol (fixed by exchange, no negotiation, no WIT change)

- Page = 65536 bytes; `pageCount = ceil(extent / 65536)`.
- The host stages up to 16 consecutive pages (1 MiB) with `stage-command-page` before one `poll`, never in a turn with a natural-source control event. Pending acknowledgements cross in their own turns first.
- The same poll answers `naturalSourceAck{phase: page}`. `accepted` with `pageIndex = n` is cumulative: the host goes on from `n + 1` and resends what it had staged past `n`. `pending` with `n`: the host polls without staging. `retry` / backpressure: restage. A staging turn without a receipt counts as not taken.
- Carriage: `ShardCommandIngressPage.following` holds pages 2 to 16; the component bridge and the store worker's poll lane stage them all before the poll.
- Window: 16 pages at first, then one more than the guest last took (doubling back up while it takes all), so little is restaged.
- Turns for 100 MiB (counted in the test): 104 when every page is taken, 204 at 8 per turn (1,806 pages staged), 404 at 4 per turn (2,010 staged).
- exchange estimates about 4 pages per turn under today's admission (128 items, 1 MiB copy, `🏛️host-driver-policy.json`), so about 404 turns for 100 MiB; "well under 10 s" then needs a turn under about 25 ms. A grant below 64 KiB copy per turn needs several turns per page. Not measured.

**Both sides must switch together.** The host now always sends 64 KiB pages. A guest built before exchange's change expects 4 KiB pages, so opening a text, PDF or XLSX file above 8 MiB with such a build is refused. The wgpu twin driver still sends 4 KiB pages; exchange's guest accepts any page of 1 to 65,536 bytes, so it stays valid and only slower.

## Password-protected files above 8 MiB

The paged route cannot ask for a password. When the guest's refusal names `natural-file.secret-rejected` (in the ack's `fault` or in the thrown fault), Open shows "protected by a password, only files up to 8 MiB" (EN, DE). This needs the guest to send that marker; until the `fault` field exists, the generic failure notice is shown.

Later change: the host reads the receipt's `notice` (not `fault` or `consumedBytes`); see `hosted-file-actions-1222.md`.

## File-taking actions (agreed with exchange)

- Capability: the import action declares argument defaults `fileAccept`, `fileMediaType`, `fileMaximumBytes`.
- Prepare goes to the existing instance with the optional field `action: { id, args }` (args: the packed `RequestFileOpen` args), sent only when declared.
- Declaration: `{ formatKind: action id, extension: picked extension, mediaType: fileMediaType, binary: true }`.
- Acks may carry `consumedBytes` and `fault`; both are read when present. A refusal shows the generic "import failed" notice until the fault text is wired up.

No guest declares this yet, and the Rust side of the `action` field does not exist, so the path is dormant.

## Files

- New: E/`🔌️PluginRuntime/📚️natural-source` (driver, fixture, test); E/`🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action`.
- Changed: `🔌️PluginRuntime` (`🚚️handle-turn-drive`: `holdNaturalSourceLane`, shared `settleIngressTurns`; `🧩️module-loader`; `🧷️handle-contract`); `📤️document-transfer-tabs/🔶️scope`; `📂️picked-file-opening` (`PickedFileRefusedV1`); `📥️document-load-effects`. `naturalFileActionV1` lives in the new `📚️natural-file-action` module.
- `🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source`: the bridge dropped `naturalSourceAck`; it is now forwarded. The browser build must include this.
- `📦️packages/🟦️typescript/🎭️actor/📮️shard-client/📜️wire`: re-exports two types.
- New: `📚️natural-source/🚪️runtime` (`openNaturalSource`, `sendNaturalSourceAction` behind ports, so they can be tested).
- `📮️shard-client/📜️wire` (`following`), its ingress-pages test, the component bridge and `🏪️store/.../🛤️poll-lanes` stage the following pages.
- `🛠️ShellHelpers/🎞️media-import` (`isOpenSecretRefusalV1` reads the fault bytes), `📂️picked-file-opening/🔣️.json` (new reason).
- Test config: two include lines.

## Unverified and limits

- Nothing has crossed a real guest or browser. In particular: 16 stages before one poll through the worker and bridge, the event shapes, and publication of the loaded document after `complete`.
- Limits after the transfer stay: the guest's own maximum (BIM 96 MiB once exchange's patch is in), and the 16 MiB document archive.
- The Open flow branch in `📤️document-transfer-tabs` (paged choice and password notice) has no test of its own.

## Tests

| Suite | Result |
|---|---|
| `📚️natural-source/🧪️tests/🟦️.test.ts` (bun): UTF-8 across page and read boundaries, refused window offered again, partly taken windows arrive unchanged, unsupported guest reads nothing, round trips for 100 MiB (3 cases), 200 MiB with 1 MiB read chunks and flat memory, cancel in the middle, unreadable file | 13 pass |
| `🚪️runtime.test.ts` (bun), fake guest: open, refused prepare, refused open, refused page, cancel, action on a live instance | 6 pass |
| `📚️file-actions.test.ts` (bun) | 5 pass |
| `🔑️open-secret` (vitest) | pass (16) |
| `📥️document-load-effects`, `🗜️package-routing` (vitest, before the page change) | pass |
| `📂️picked-file-opening`, `💾️media-export-and-natural-files` (vitest) | not run: `✂️surface-intersections` has still not arrived |
| `tsc` over the touched modules | no errors in the non-test modules |
