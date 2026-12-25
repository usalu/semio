# 🚦️ Lost input and stale tool prompt

Run 2026-12-24. Browser: headless Chrome with real CDP pointer events, 1400×900, `input-order-run.mjs <url> <boxes per spacing> <spacings> <trials per rest case>`. Builds: `publish-site.sh bundle` + `assemble` from `~/.sbc/w` into a test stage (removed afterwards), with the guest in `~/.sbc/i/cad` as it was before the 19:10 rebuild. Nothing was published, no git writes.

## Causes (all on the page, no Rust change needed)

1. **Shift+B then fast clicks (read + reproduced).** A press was routed by the engagement state the page last had; `startTool` was not settled. Old site, 6 boxes each: 0/6 at 10 and 50 ms, 0/6 at 120 ms, 4/6 at 300 ms.
2. **A command settles before its result is on screen (seen in the trace).** A typed operation's outcome resolves while the refresh its completion asked for is still running. 2 of 57 boxes at 10 ms were still lost with cause 1 fixed.
3. **Stale tool prompt after a commit (reproduced).** `worldPointerUp`/`Move` left while `worldPointerDown`'s turn was unsettled, read the window transient from before the commit and wrote the old session back. Old site: sphere with the button held 100 ms 5/6 stale, box height as first commit of a session 3/24. Not the window id of the effect dispatch: the press path alone does it.

## Fixes (in `~/.sbc/w` and live)

- `🧱️elements/🚦️input-order/🟦️.ts`: input barrier (a person's commands; key turns from the keystroke on; settled only once the refresh lane has published), bounded per-viewport queue (256, hover moves merge), send lane.
- `🌐️World3dHost/🚦️held-input/🟦️.ts`: holds pointer events of the viewport with their point, modifiers and camera; delivers them in order; a refused command drops them with a notice (en/de).
- `active-utility`: down, move and up of a tool leave one at a time, each after the turn before has settled.
- `ShellHost` shell-actions, document-transfer-ref (keys), contributions-refresh; `ui-refresh` coalescer got `published()`.
- `instance-node` (`~/.sbc/w` only): `world3dHitBehindSurface` accepts a missing intersection list (2 component tests failed on it).

## Results with the fixes

Every trial checks: exactly one object more, prompt gone ≤ 500 ms after the object appears, no further input. Half of the box presses have no preceding `pointermove`.

| Case | Result |
|---|---|
| Box, 10 / 50 / 120 / 300 ms spacing | 50/50 each, 0 lost |
| Box height, rest 1 s / 3 s / no hover | 10/10 each |
| Sphere by search, rest 1 s / 3 s / no hover | 10/10 each |
| Sphere, button held 100 ms, rest 0 and 50 ms | 12/12 |
| Box first commit of a fresh session | 6/6 |

After a burst the object appears up to 1.9 s after the last release (the held presses run one turn after another); the drag preview path is unchanged.

Tests: `🌐️World3dHost/🧪️tests/🚦️input-order` (ordering, barrier, lane, held viewport). `~/.sbc/w`: World3dHost suite 164/164 (20 files). Live tree at 20:07: the new test passed earlier; the suite then failed to load 15 of 21 files on imports of files that do not exist yet (`local-original-effect.ts`, `☀️lighting`, `🎁️sample-hand-over`, others' work in progress). Type check: only an earlier, pre-`published()` pass over the changed files, no error reported in them; not repeated.

## Open

- **The plugin traps after about 120 boxes (with their undos) in one page session**, also on the unchanged `~/.sbc/site-good`: `original-turn.semantic UnsupportedOwner: context projection retains no matching original Store issuer`, then `plugin.actor-trapped` and "This plugin stopped". Seen twice (test build, and site-good after 123 boxes). Guest/runtime, not looked into.
- **Head bar click swallowed once:** not reproduced, 24 tries (click and small drag selection, 0–400 ms later, "Inspection").
- Live `instance-node` was changed by someone else at 19:11 and no longer has `WideEdges`/`world3dHitBehindSurface`, which `section-and-edges.test.ts` imports. Not touched.
- Live `engagement-pointer` test imports `🎥️engagement-camera.json`, which was missing at 18:55 (others' camera work in `active-utility`).
- Keys and panel buttons are not held behind an unsettled command; only World viewport pointer events and the tool's own pointer messages are ordered.

## Second round (2026-12-24, 20:00–23:00)

Builds from `~/.sbc/w` into a test stage with the guest in `~/.sbc/i/cad` of the day; carried over to the live tree by meaning.

### Restart after "This plugin stopped"
- `ShellHost/🛟️browser-recovery`: in a shell without a server, **Restart** reloads the page (the last saved document opens from the browser). Two early stops in a row: notice with **Download backup**, **New document** and **Open last working state** (copy taken only after the program went on for 20 s), en + de.
- Real trap (≈126 boxes), test build: restart and last-working-state both ran. **With the old guest a large document loads only partly after reload** (Shape window 15 of 35, differs from reload to reload); not a page fix, recheck with the new guest. New document in the live tree not verified (live document handling is being rewritten by others).

### Keys and buttons behind a command
- `ShellHost/🚦️held-controls`, one queue with the viewport. Keys and buttons also wait for a tool's press turns (they may commit); the viewport does not, so dragging keeps previewing. Held at most 3 s, so a long calculation does not freeze the app.
- Undo/redo pressed right as the object appears / vanishes: 40/40 and 40/40. Escape 10–2500 ms after Shift+B ends the tool.
- "There is nothing to undo" notice added; not seen in the browser (a fresh document has history).
- Fixed while testing: keys were replayed before the key listener was re-attached (lost silently).

### Burst delay
Measured after three fast clicks: ≈1.3–2 s. Six guest turns (down and up per click, ≈60–140 ms each, one after another so none reads a stale tool state), after `startTool` and its full refresh; hover/move turns and full refresh passes run between them. **Not reduced**; the remaining gain is in the guest (one turn per click, narrower refresh scope).

### After a reload nothing could be created
- Cause (guest): new ids restart at `object-1`; the insert is refused as duplicate. Confirmed on the page (ids, stored archive does not grow). Fix by a61a4575d9650d7e2, needs a guest rebuild.
- Page: a finished operation with a fault now always shows a notice (all three completion subscriptions), and refused tool presses are shown although their origin is `gesture`. **The refused insert arrived without any fault**, so the guest must put it into the completion; asked a61a.
- `after-reload-phases-run.mjs`: box, sphere, difference, delete, import, each with undo and redo, after a reload. On v5 with 3 boxes before the reload: box 0/3. Run with 3 per kind only, not 20: repeat with the new guest.

### Seen, not fixed
- After a difference, the first redo of a later delete does nothing (also on `site-good`): guest history.
- Difference by automated clicks selects the second object only 3 of 4 times (v5 and test build).
- The headless browser sometimes closes during long runs on this machine.

Unit tests: `World3dHost/🧪️tests/🚦️input-order`, `ShellHost/🛟️browser-recovery/🧪️tests`. No full type check of these changes.

## Third round (2026-12-25)

### A saved document that does not load
- The page learns the end of a load from the promise of `loadAppDocumentArchive` (read-back handler). A rejected load, a damaged archive, an unmergeable one or fewer members than the archive names now cover the editor with "This document could not be opened completely" (original bytes as backup, Try again, New document); the status says so; nothing is written while loading or after a failure. Damaged-archive run: stored hash identical before and after. No declared load result is needed for this.
- The loading percentage jumps to 99 % early and stays there: the guest's `completed/total` does not describe the time.

### Saved sessions and reopening (test build from `w`, guest of 01:19)
| Session | Saved with | Reopen |
|---|---|---|
| 150 boxes, undo/redo every 5th (165 objects, 409 KB) | site-v6 | 5/5 whole, 19–20 s |
| 250 edits (675 KB) | test build | 4/4 refused: `member-too-large` 320518 > 262144 |
| 400 edits (1.07 MB) | test build | 2/2 refused: 510485 > 262144 |

The 165 case on v6 was not a failed load: the program held the document and the window did not repaint until the next input. No retry, patience or polling was added to the page. Profiles: scratchpad `profile250`, `profile400` (origin `127.0.0.1:8793`), the first test for v9.

### Memory
Cause: every instance node kept the scene string of the render it mounted in, through the host's inline `onWorldPick` closure. `🌐️World3dHost/🪝️stable-handlers`. Before → after: heap at 120 edits 137.8 → 59.5 MB; 0.83 → 0.09 MB per edit from 20 to 120 edits; GL objects per undo/redo constant (4 per object).

### One box, main-thread and turns (test build, clicks 900 ms apart)
| Objects | Release → object | Turns | Guest | Bytes in | Main thread busy |
|---|---|---|---|---|---|
| 20 | 388 ms | 32 | 305 ms | 69 KB | 257 ms (browser paint/GL 191) |
| 150 | 391 ms | 24 | 307 ms | 398 KB | 248 ms (browser 189, JS 43, GC 13) |

Only the bytes received grow (≈2.6 KB per object). With clicks 40 ms apart: 1.07 s at 20 and 1.45 s at 150 after the last release, ≈75 % guest; after blocking the replayed instance pick during a tool: 0.93–0.95 s at 20. The preview stays on screen until the object replaces it (no gap).

### Search line and size warning
- Enter acts on the text in the field, not on what the list was computed from; line actions (`engagementInput`, submit, pick) leave one at a time so the guest's line cannot be an older one.
- `🛠️ShellHelpers/💾️saved-state/📏️document-size`: warns from 80 % of the bounds the program declares (`manifest.documentLimits`, asked from a61a; none is declared yet, so nothing is claimed) and never shows "Saved" above them. It writes and refuses nothing differently.

Not done: objects shown as they arrive during a load.

Saved sessions kept in `~/.sbc/saved-sessions/{edits150-v6,edits250,edits400}` (origin `http://127.0.0.1:8793`). Check a new build: serve it on that port, copy a profile, `node reopen-run.mjs http://127.0.0.1:8793/ <copy> <png>`; 250 and 400 must open with 265 and 415 objects. Not run on v9: it was not assembled by 02:47.

**v9 (`~/.sbc/site-v9`), saved sessions reopened, one run each:** 250 edits → all 265 objects after 34 s; 400 edits → all 415 objects after 50 s. Stored bytes unchanged in size (675048 B, 1073155 B).

## Fourth round (2026-12-25, after v9)

### Wrong tool from the search line
Typed characters were lost: while a command ran, keys typed before the search field had the focus were held and replayed as key events, which type nothing; "sp" stayed and started "Split". Replayed characters are now written into the focused field, and typing waits its turn behind held keys. v9: 38 wrong tools in 200 after a reload; with the fix: 0 in 200.

### `completion-unconfirmed` and lost draws
It means the action was admitted as a typed operation and its completion was not heard within 30 s (or all 32 waiter slots were taken); it may still run. The barrier no longer treats it as a failure (held inputs are delivered), routing commands hold input up to 30 s instead of 3 s, and a browser document counts as loading from the moment it is opened, so nothing can be started against a half-loaded one. Not verified against the original lost draw.

### Guest memory
- 536870912 came from the guest: it never read the grant in `instance-open`, so it warned at 60 % and refused at 85 % of 512 MiB. Fixed in the reactor (needs a guest build; not compiled here). The page now grants the device ceiling to a program that declares nothing (2 GiB / 1 GiB / 512 MiB); the worker rewrites the module maximum to it.
- A refused allocation traps the guest and shows the recovery panel; the saved document is kept.

| Case (test build, v9-time guest) | Guest memory |
|---|---|
| Start (house, 15 objects) | 118 MB |
| 100 / 200 / 300 / 400 / 500 boxes drawn | 150 / 189 / 247 / 324 / 418 MB |
| OBJ import, 200 boxes (107 s) | 291 MB (0.86 MB per box); after reload 265 MB |
| OBJ import, 500 boxes | 600 MB, fails after 428 s: `import-media advanced 4096 publication units without moving its ladder`, nothing imported |

The reading after the 500-edit reopen (136 MB) is not trustworthy: the guest printed 322 MB during that load.

### Time from the last click (median per 100 edits)
1014, 1147, 1178, 1223, 1364 ms; worst 2318 ms; 0 of 500 draws lost.

## 25 Dec: editing what exists, undo and redo, opening display, guest memory

- Page fixes in `~/.sbc/w`: opening display without percent (phase, record counter, seconds, steps, "takes unusually long" after 60 s); one undo author per tab, kept across reload and tab close (Web Locks), so steps from before a reload can be undone; arrow keys nudge the selection (1 m, Shift 10 m, one step per burst), taken in the capture phase because the canvas consumes arrows; `edit-phases-run.mjs`.
- Not page defects: marquee is Shift+drag (a plain drag orbits); the gumball has no scale handles because the guest sends `scaleAxes: false` (`✏️editor/🎭️modes/✏️edit/🦀️.rs`, asserted by its view-model test).
- Inspector text fields sent nothing: the guest bound `Trigger::Change` on `commit: "blur"` inputs, which dispatch `Trigger::Commit` (guest fix, v12).
- Guest memory, black-box scan of the wasm linear memory: 50 boxes 138 MB, 300 boxes 247 MB, reopened (315 objects) 128 MB. After 300 edits there are about 40,000 copies each of the per-object attribute names (`spatial.shape.primitive.box`, `hasOrientation`, `nameOrdinal`), about the sum of the object counts over all edits, against about 1,200 after a reopen. So something in the running session holds or churns a full document per edit. The scan cannot tell live blocks from freed ones, and the Rust owner is not identified. A bounded form would keep inverse operations per edit and a full snapshot only every N edits, for a fixed number of them.

- Every action once: `every-action.md` (247 entries), script `actions-run.mjs`; `PART=1/3` runs a third.
