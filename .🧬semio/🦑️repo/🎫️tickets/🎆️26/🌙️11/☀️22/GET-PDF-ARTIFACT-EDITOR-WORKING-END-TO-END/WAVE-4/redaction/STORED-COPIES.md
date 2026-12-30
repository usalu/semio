# Stored copies of a document after a removal

## Step 1: before the fix (site `rd-copies`)

Probe `probe-stored.ts`; every IndexedDB database, OPFS, Cache Storage, localStorage and sessionStorage dumped, archives decompressed offline with `decode-archive.py` (genesis and history separately). The probe's own in-page scan misses raw deflate and reports no hits at all: ignore its `hits` column, only the offline decoding counts.

| scenario | `autosave/<id>` | `local-documents/<hash>/<id>` |
|---|---|---|
| import, typed secret, **reload**, redact line and picture (one copy before) | clean | clean |
| import, typed secret undone, **reload**, Remove hidden information | typed secret gone | typed secret gone |
| import, Remove hidden information, typed secret, **reload**, redact (two copies before) | clean | **secret line and picture stay**, also after Save and another reload |

Proved: the suspicion holds once two copies of an id exist before the removal. The plain "one reload" case is refuted. Controls: each secret found before the removal, "Kept line on page one" found after it.

## Step 2: the fix (site `rd-copies-fixed`)

New module `ShellHost/🧽️stored-copies`. A confirmed `apply-redactions` or `remove-hidden-information` is noted at dispatch; its document load marks `semio.removal.pending` (localStorage: id to digest of the clean archive) **before** anything is written, then every `browser:data` folder that holds the id (listed from IndexedDB `semio.backbone`) takes the clean archive by one atomic replacing write and is read back. The mark goes only when all copies are clean; otherwise the person is told (English, German) then and at every start. A start finishes a pending removal when one copy already holds the clean archive.

| (b)/(a) | state |
|---|---|
| (a) bytes change only on a person's act | only the two confirmed removals and (patch) Delete; unlisting, retire, reopening, failed loads change nothing |
| (b) Delete asks first and says it is final | the existing confirmation does; no side-effect deletion added |
| (b) Delete removes all copies | **patch only**, `stored-copies-note-files.patch` (`💽️browser-documents/🟦️.tsx`), not applied, not run |
| (c) replace, read back, keep and tell on failure | live |

## Proof after the fix

Same probe on `rd-copies-fixed`, same offline decoding:

- two copies before (the failing case): both clean after the redaction, after Save and after reload;
- one copy before, reload, redact: both clean at every reading;
- reload, Remove hidden information: typed secret gone from both (the visible line and picture stay, as they must);
- a pending mark that cannot be finished: the notice appeared at the first and at the second start.

Unit tests `🧽️stored-copies/🧪️tests` (12 pass): which actions count, every copy cleaned, a refused write keeps that copy and tells, an unapplied load changes nothing, a crash between the writes and before them, delete of all copies, the listing against the real browser folder store. `tsc` reports no error in the touched files (39 errors elsewhere, not examined).

## Not proven, limits

- The notice text was reworded after the browser run; the run showed the earlier wording.
- A crash before the first write cannot be finished automatically: the person is told at every start until a removal is run again (or, with the patch, the document is deleted). Forced in unit tests and by a planted mark, not by killing a browser.
- A real write failure (quota) was only simulated in unit tests.
- A second tab open on the same document: not checked.
- The removal is recognised by the two action ids, named in the framework module: the manifest declares both `destructive: false`, so nothing declares it (a Rust change).
- The space home's `delete-virtual-file-system-node` (retire) still only unlists: its copies stay.
- Copies outside this browser (saved files, synced folders, a hub) are not touched.
- "The input could not be delivered." appeared after some redactions before the fix; not examined.
- No third-party library oracle for this feature beyond Python's zlib decoding of the stored bytes.
- The note session changed `💽️browser-documents` at 02:37, after both proof sites were built; the unit tests passed before and after, the browser proof was not repeated on it. The patch was regenerated against that version.
