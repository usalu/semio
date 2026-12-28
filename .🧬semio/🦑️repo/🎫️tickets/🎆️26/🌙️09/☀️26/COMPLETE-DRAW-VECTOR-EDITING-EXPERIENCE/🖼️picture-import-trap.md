# Pasting a picture traps the program (a212's finding; a9ff, by reading)

**Seen:** `original work loan callback spent 65585 of 65536 issued work units … (stage image-import)`, then Plugin Recovery; only with larger pictures.

**Read:** the import job's loop charges one unit a run and runs until the loan is empty (`while !cx.should_yield()`), and it is the only charge inside the job. The 49 extra units are charged in the same turn behind the job (which call, not traced); fuel saturates at zero, so the loan reads as overspent. A small picture ends inside one turn, which fits what was seen.

**Fix (list `image-import-loan`, never compiled):** the step stops with 1,024 units left (an eighth of a smaller loan). Law: a 200 × 200 noise PNG imports. Whether the law is red without the fix depends on the test caller charging the same way; not proven.

**Not covered**
- An overrun still **traps**. Answering it as a refusal is in the framework's turn custody, not in Draw.
- PNG 116 px and JPEG 130 px import and then the drawing does not open after reload: not explained, not the same message. Needs the reload's own refusal text.
- A flat 300 × 300 PNG "could not be shown in time": not looked at.
- Other jobs of the same shape (document and PDF import, export, region job) may run into the same edge; not audited.

## Second pass (a9ff, night of 26/27 December; lists, nothing compiled)

1. **The 49 units: not found by reading.** The loan (`…/🔄️full-operation`, `with_original_work_loan(step_fuel, …)`) wraps the whole session pump, so the job is lent the full quantum and everything the worker and the return path charge after the job callback comes on top; several sites do (`consume_fuel(1)` and effect work). List `fuel-overspend-probe` (temporary) prints the caller of every charge past the loan: apply it **without** `image-import-loan`'s margin (the law edit alone), run the law once, remove the probe, then give that charge its own room where the loan is issued. Until then the margin is a stop-gap and not the cure.
2. **Reload: not explained.** a212 has no refusal text: after reload no layer status within about 7 s, no notice. So it may be a slow or a stopped load and not a refusal. It is not the 128-operation bound (an import is a few operations) nor the 1 MiB text limit (47 KB and 17 KB files fail while a 23 KB one works: the threshold follows pixels, about 8,100 to 13,500, not bytes). Needs the console at boot or the stored bytes on aa3cfb07400378c9a's bench.
3. **Sweep law:** `picture-sweep-law`, archive crate: 1×1 to 4,000×3,000, PNG and JPEG, noise and flat: import, save, open, equal; rounds printed on failure, so the reload case shows here too. The file limit is **25 MiB** (`PICTURE_FILE_LIMIT`), not 32; further bounds 50 M pixels, side 16,384; each has a sentence (`drawing.import.image-file-limit`, `-pixel-limit`). Above the file limit the law checks that nothing changes, not the sentence's text. JPEG inputs come from our own writer: no third-party one is in the workspace.
4. **Overrun as a refusal (later):** `with_work_loan` answers an overspent loan and a replaced context alike, with `InvariantViolated`, which the turn treats as a trap. Proposal: overspend returns a `WorkLimit` refusal; the retained job treats it as a reducer fault, is closed (never resumed) and the person sees a sentence. Cost: the loan's two answers, one arm in the retained job, a notice in EN and DE, one law per arm; framework, shared with every program, so its own round.
5. **Colour, transparency, orientation:** the picture-pixels fixtures already hold EXIF orientations 1 to 8 as JPEG and PNG (RGBA), grey, progressive, 16-bit and palette, with `sharp` as the third party. Not run by me. Not covered there: embedded colour profiles and CMYK JPEG.

## Reopen: refused, reproduced by aa3cfb07400378c9a (27 December)
Saved sizes 104 and 127 KB open; 206 and 263 KB are refused after about 8 s: `plugin.document-load.failed`, "no progress … guest-internal stall", phase `HydrateParent`, 382/385. A release blocker.

**Why (by reading):** the load is ended after **64 status polls** with an unchanged `completed` (`DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS`), not after the 30 s the text names. During parent hydration `completed` grows only when the hydration cursor (`progress_mark`: phase, record, operation, edit …) moves. Work inside one large operation moves none of these, so a picture's bytes are being handled while the count stands still. A new root: not the slice, not the 128 operations, not a reader text limit.

**Cure (list `picture-reopen`, one place, never compiled):** a turn that copied, reserved or released bytes counts as progress too. Fuel and time still do not; the 30 s rule on the cursor still ends a spin. Its law is `picture-sweep-law` (116 and 130 px are in it). **Not proven:** if the long sub-step posts no bytes, the law stays red; then the receiving cursor itself has to report its position (`OpBinaryReceivingCursor::diagnostic_progress`). The preview cannot be helped without a rebuild.

**Also seen once by aa3:** a 90 px JPEG import that never ended (3.5 M turns, then `actor-poll.terminal`). Not explained.
