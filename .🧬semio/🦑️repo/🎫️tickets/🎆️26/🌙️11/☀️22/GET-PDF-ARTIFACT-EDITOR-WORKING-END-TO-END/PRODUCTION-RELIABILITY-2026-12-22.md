# PDF 1.7 production reliability audit (2026-12-22)

Method: static reading only; nothing was built or run. "Confirmed" means the code path was traced to open or Save and no guard was found.
All paths are under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/`.

## 1. Critical: reference cycles abort the process on open
- Where: `🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs:104,152-153` (`lift_action`); `🔨️modules/🎨️colour/🦀️.rs:80,108,158,185` (`lift_function`, `lift_colour_space`).
- Trigger: `5 0 obj <</S/Named/N/NextPage/Next 5 0 R>>` used as a link `/A`; `10 0 obj [/Indexed 10 0 R 1 (ab)]` as a page colour space; a type 3 function listing itself in `/Functions`.
- Consequence: unbounded recursion, stack overflow, whole process dies. `GraphSource::deref` has no cycle guard; the controlled lift's `reach` quote is depth-bounded but the lift it then calls is not.
- Fix: carry a visited set plus depth limit (32) through all three; drop the cyclic edge or return a typed refusal.
- Test: one fixture per cycle, opened through both the synchronous and the controlled decoder; qpdf as oracle that the file parses.

## 2. Critical: saving an encrypted PDF changes its passwords
- Where: `🔨️modules/🔐️encryption/🦀️.rs:691` stores the typed password as `user_password` with `owner_password: None`; `:704` then uses it for both. Route: `✏️editor/💾️native-save/🧱️program.rs:152`.
- Trigger: open any encrypted file, edit, Save.
- Consequence: opened with the owner password, the original user password no longer opens the file. Opened with the user password (often empty), the owner password is replaced by it, so permission restrictions are lost. The plaintext password is also a snapshot field (`PdfEncryption.user_password`).
- Fix: keep the original `/Encrypt` entries (O, U, OE, UE, Perms, P) and file key in local-only custody and re-emit them; refuse Save without them. Keep secrets out of the snapshot.
- Test: fixture with distinct passwords; after Save, qpdf opens with both, permissions unchanged.

## 3. High: Save silently breaks digital signatures
- Where: `🧱️program.rs:180` falls back to a full rewrite on any increment refusal; custody is an in-process static, 16 entries / 128 MiB (`🚪️io/📥️import/🗃️original-custody/🦀️.rs:15,18,142`). Nothing checks for signatures.
- Trigger: signed PDF; restart the app (or open 16 other files), edit, Save. Also any edit the appended route refuses.
- Consequence: `/ByteRange` no longer matches; Save reports success.
- Fix: persist the original bytes locally with the document; refuse the rewrite when the graph has a `/Sig` with `ByteRange` (bilingual notice, or explicit consent).
- Test: signed fixture, cleared custody, Save; assert refusal or byte-prefix preservation; verify with pdfsig.

## 4. High: JBIG2 globals and indirect CCITT parameters are lost on import
- Where: `🔨️modules/🗜️filters/🎚️decoded-stream/🦀️.rs:170-177,359` falls back to `🗜️filters/🦀️.rs:429,497`, which cannot follow references; `retain_stream_entry` then drops `/DecodeParms`.
- Trigger: image with `/DecodeParms <</JBIG2Globals 9 0 R>>`, or `/DecodeParms 9 0 R` on CCITT.
- Consequence: encrypted Save and full export write the image without globals (undecodable) or with default CCITT parameters (garbled).
- Fix: resolve parameters before normalizing, or keep `/Filter` and `/DecodeParms` as authored when they cannot be resolved. Also `encode_stream` writes globals as a direct stream inside a dictionary (`🗜️filters/🦀️.rs:591`), which is invalid PDF; emit an indirect object.
- Test: both fixtures through encrypted Save and export; compare rendered pixels with pdfium or poppler.

## 5. High: scanned PDFs cannot be saved once the original is not held
- Where: `✏️editor/💾️native-save/🧮️graph-quote.rs:142-146` rejects every filter pipeline except none, DCT, JPX and plain Flate; the reference route quotes the same graph again.
- Trigger: PDF with a CCITT or JBIG2 image; restart; change page rotation; Save.
- Consequence: Save always declines; the notice blames memory and a missing original, so the edit cannot be exported.
- Fix: write image-codec bodies as they are with regenerated `/Filter` and `/DecodeParms` (after fix 4); give unsupported filters their own cause.
- Test: CCITT fixture, cleared custody, rotate, Save, qpdf check.

## 6. Medium: correct non-ASCII passwords are rejected
- Where: `🔐️encryption/🦀️.rs:619` uses UTF-8 bytes for all revisions.
- Trigger: password `Übung` on an R2-R4 file (needs PDFDocEncoding); R6 also needs SASLprep.
- Consequence: the user cannot open their file.
- Fix: encode per revision, with raw UTF-8 as a second attempt.
- Test: qpdf-generated R4 and R6 fixtures.

## 7. Medium: appended Save mixes offset bases for files with a preamble
- Where: `✏️editor/💾️native-save/📎️original-tail.rs:34,38` reads header-relative `startxref` as absolute; `🌊️graph-writer.rs:152,188-256` writes absolute offsets while `/Prev` stays relative.
- Trigger: xref-stream PDF with a few bytes (BOM, mail prefix) before `%PDF`; edit, Save. The head scan still finds `obj … /XRef`, so it is not refused (classic tables are).
- Consequence: the appended section is inconsistent; readers must repair the file.
- Fix: find the header origin in `OriginalTail` and subtract it from all emitted offsets.
- Test: prefixed `🔗️incremental-free` stream fixture; reopen must not be brute-forced.

## Checked, no defect found
COS container depth (64); `/Prev` cycle detection and self-referencing `/Length`; page tree (visited set, 65 levels); outlines, name and number tree cycles; form XObject and form field recursion; `/Encrypt` key and entry length checks; appended Save copies the original prefix byte for byte, adds a separator, chains `/Prev`, matches table versus stream; undo after Save restores replaced objects; Save pins the canonical revision and publishes only on completion; Save fault notices exist in English and German.

## Not assessed
Font, JPX, JBIG2 and CCITT decoder internals; total decompression budget across streams (several paths pass `usize::MAX`); very deep acyclic name trees; the full xref-stream writer; content mutations; concurrent collaboration; TypeScript; import error localization in the shell.
