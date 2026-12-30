# Forms session, evening of 28 December 2026

## What had held the release up
- The offline lock refresh of `🌎️hub/🧩️compositions/📋️forms` waited 5 h for a 2,112 MB grant. Run with `repo capacity run --memory=600 -- cargo update --workspace --offline` it took 1.6 s and peaked at 265 MB. It added `semio-s-artifact-stdio-xlsx-base-worksheet-cells`, which the previous failed build lacked. Reported as blocker g1-m22-253.

## Compile faults found and fixed
1. `✍️answering/🦀️.rs` named the pack crate `semio_framework_pack`; its library is called `pack`.
2. The xlsx inferences crate used private fields of `WorkbookSheetsCursor` in another crate. The cursor now owns `retarget`; law `a_retargeted_cursor_finds_the_same_child_as_a_fresh_one`.
3. `📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs` had received the same constant and function twice at 20:12. The second copy is removed.

## Features written
- Schedule (`opensAt`, `closesAt`, read as UTC), shuffled questions and choices, https link on the thank-you page.
- Local copy of answers cleared after submit, guard against a second submit in flight, one file limit of 640 KiB.
- Sorting by every question, answer import merged in bounded turns with progress and cancel.
- Move buttons for matrix rows, disabled at the ends; pasted choice lists skip repeats.
- Browser journeys for these: discovery went from 84 to 98.

## Left out
- Feedback text per quiz question: it changes the playbook score record and every codec that carries it.
- Files above 640 KiB: they need chunked file events.

## Night of 28 to 29 December: first real browser runs
- The component links in release mode and the site bundles. Native suite: 507 passed, 0 failed ([list of fixes](native-suite-20261229.md)).
- **Storage:** the site build did not pass `staticLocalStorage`, so the app wrote to an endpoint no static host has. Fixed in the variant's Vite config and in the site manifest.
- **Start:** clicks and keys were refused for 30 s after every start (cover waiting for a camera). Now 0.8 s to the first question.
- **Reopening:** a form with an "is answered" condition never opened again. The kernel lent each operation a nesting depth of 64 and 65 is needed. The policy is `🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🔣️stock.json`, now 1024. 4096 made edits vanish with the component of that moment; not explained.
- **Stale products:** `stage-runtime-assets` has to be run again after an icon change, otherwise the package assets are refused.
- **Paths:** packing below the ticket folder exceeds 256 characters; the scripts now work in `.cache/scratch`.

## Half-delivered edits of others
The replica delivered changed files but not new ones for over an hour. Completed here because nothing linked without them: `worldMarkersWithMarqueeV1` and `marqueeMarkerTargets`, `GuestUnwrittenEditsV1.status`, `🏗️build/⏯️steps/🟦️.ts`, the rename to `BrowserActorPublicationUnconfirmedV1`. The missing files of `🚉️land` arrived later from their author; an in-memory overlay used until then is gone.

## Tools
- `forms-preview.ts` packs and serves the current bundle, `reload-probe.ts` measures start and reload, `reopen-bisect.ts` tells which edit keeps a form from opening.

## Morning of 29 December: release candidate
- Component 11 passed 89 of 98 journeys. Fixed since in Rust or TypeScript: second tab, import of 2,000 questions, paged images, display budget. One phone-width failure did not recur in 8 repeats.
- Component 12 passed 91 of 98. The seven failures had three causes, all fixed:
  1. **Next and Submit refused in forms with a large option picture.** The window kept the questions "as seen" with the pictures of their options. Option pictures are left out now, and an option counts as changed only when its value or label changes. The same limit refused about 100,000 typed characters: answers above 64 KB stay in the open window and are not kept for a reload.
  2. **"could not be opened as a document" after importing the same file twice.** The program's own message sometimes arrives in a turn before the end of the operation. `🗣️program-notices` counts it wherever it arrives.
  3. **Scrolling 2,000 questions: 117 ms frames.** Every inserted row restyled the whole page, 39 ms each, because of two `:has()` rules that match any element. One is now anchored to `tree-property-header`, the other (`data-kit-node`) matched nothing in the repository and is gone: 2.4 ms. The window inset no longer measures on every content change, and the intake looks at the clock every 8 steps.
- Component 13 carries the Rust part. Native laws: `a_picture_of_two_megabytes_never_blocks_the_next_page`, `an_answer_of_sixty_kilobytes_…`, `the_longest_answer_…`.
- `has.probe.ts` measures the cost of each `:has()` rule, `scroll.probe.ts` profiles the builder.
- Plain `cargo` without a reservation is ended by the host warden (exit 143). `repo capacity run --memory=2500 -- <command>` is the way; preview servers hold a reservation too and must be stopped after use.

## Limits that remain
- Answers above 64 KB in total are not kept for a reload.
- A reload within about 300 ms of typing loses that last answer.
- A second tab of the same form does not follow live; it takes over once the first closes.
- Schedule times are UTC. Files above 640 KiB are refused. Quiz questions have no feedback text. Ranking looks like checkboxes in the builder preview.
- The TypeScript type check was never admitted for lack of free memory, so it has not run.
- Shell tests that failed before this work and still do: two Panel focus tests, one `browser-store` wording test, the handover component test.

## Installing
`install-tested.ts <preview work folder> <journey report>` publishes only bytes whose journeys all passed and compares every file afterwards. `publish-forms.ts` with its build and native receipts was not used.

## Installed
Release `80f921de1f7e`, 1,255 files, 88 MB, is in the Pages checkout, uncommitted. 98 of 98 journeys passed on these bytes, then 6 of 6 smoke journeys on the installed folder behind a plain web server (first visit 1.6 s, reload 1.2 s). `CNAME` and `README.md` of the checkout were kept.

Last interface changes: an owed frame goes before more queued intake work (slowest frames 50 ms at 2,000 questions), the document library gives the focus back when it closes, unchosen options show an empty mark.
