# Unstored recovery with unavailable images

The unstored Save file path failed when a referenced image was missing: its temporary image scope returned an absent hash and the document encoder received an undefined blob. A damaged blob was likewise passed into the portable file. The shell also announced that the document was saved before the file picker had finished.

Temporary export now includes only verified available image blobs. Persistent image scopes still retain missing references. The shell reports the existing localized partial-file warning only after successful delivery, and only while the same document remains active. The original captured archive is retained in the file; missing images remain missing rather than being reconstructed.

The language-neutral absent/damaged fixture is checked with independent SQLite and BLAKE3 libraries. Before the fix both cases failed (run 20261230T062211378Z-99924-k4bmox); afterward the focused image custody suite passed 10 tests, 38 assertions (20261230T062344845Z-54368-2mgdn3). The actual mounted shell with real image store and controlled picker first failed before reaching the picker (20261230T062308710Z-95990-dcm283), then exposed the premature notification (20261230T062351701Z-66730-qzarsm). After both fixes it passed 1/1 (20261230T062526293Z-17926-lnkqjb). This is a JSDOM test with an IndexedDB double, synthetic app and controlled picker, not a live browser run.

## Partial file reopen

The production temporary image scope and portable encoder now have a write→read acceptance test through the actual library open and memory-backed browser store. The synthetic wire archive contains both available and absent image hash strings; the restored archive is byte-for-byte identical, its decoded payload retains both strings, the available attachment is present, and the absent attachment stays absent. The document name and schema survive import. This establishes portable container and store behavior; the synthetic payload is not a real Draw document and this does not prove rendered missing-image behavior in a browser. No product reader change was needed.

The focused acceptance passed 1/1 with six assertions (20261230T062713992Z-88670-7p7rcz). The full library suite passed 37/37, 140 assertions (20261230T062720390Z-723-1k0hg4).
