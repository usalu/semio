# Redaction and removal of hidden information

## Final patch for the next engine build

`save-declines-unapplied-redaction.patch` is **final**: apply it with `git apply` from the repo root (`git apply --check` passed on 2026-12-25; regenerate with `python3 make-patch.py <output>` if the sources moved).

It makes both Save paths (natural export and graph save) decline with `stdio.pdf.save-declined-redaction` (English and German) while redaction marks are not applied, and adds one Rust unit test. It has **not been compiled** here: another session compiles the live tree. The fault list in the stdio-pdf component descriptor is generated and follows at the next describe.

Trade-off: a PDF with marks that are not applied yet, also one received with marks, cannot be saved until they are applied or deleted.

## Cause of `shell.hostEffects.owner-not-current` (fixed in the live tree)

The pass that loads a removal result closes the browser-kept document before loading (`ShellHost/⚡️host-effects/📥️document-load-effects`, branch `kept`), which changed the mount its own owner is compared against. Fixed with `detachShellEffectOwnerMountV1` (`🗨️dialog-origin`). A dropped `loadDocument` is now an error notice.

## What browser storage holds (site 6263, before the 00:58 change of the browser documents)

IndexedDB `semio.backbone`; every archive split into genesis (`parent_pack` is the genesis, `print_document_pack`) and history, both decompressed. Probe: `probe-reload.ts`, `decode-archive.py`.

| stored document (same id) | before redaction | after redaction, Save, reload |
|---|---|---|
| `autosave/<id>` genesis / history | not yet stored | clean (kept text found) |
| `local-documents/<hash>/<id>` genesis | secret line | **secret line** |
| `local-documents/<hash>/<id>` history | secret typed before | **secret typed before** |

The bytes of a removed picture also remain in `local-documents/<id>`. Undo after a redaction does not bring anything back. Shown and saved content is correct at 2, 5 and 15 s, after Save and after a reload.

## Measured

First Save after applying a redaction: 6.1 s (was 123 s).

## Current state (site 6267, built 01:06, with the replaced browser documents)

One document id throughout (redaction of text, of a picture, and "Remove hidden information"); `local-documents/<id>` and `autosave/<id>` are both replaced with a clean genesis and history. No `blob\0…` key exists: PDF pictures do not use the blob store. So the gap of the table above is closed for a document opened and cleaned in the same page run. Logs: `../../🗑️generated/rd-library*`.

Not proven: a redaction after a reload or after the folder binding moved (only the bound copy is written by `replaceBrowserDocumentV1`, so `local-documents/<id>` may stay old); OPFS and Cache Storage were walked and held nothing; a second tab on the same document (the second tab opened a blank document of its own, and a reload of the first tab then showed that blank one).

## Open, not implemented

1. After a removal, write every copy of the id (all folder bindings and the local catalog target), read back, compare; keep and tell on failure, again at the next start.
2. Explicit delete removes all copies. Senders of retire: `💽️browser-documents/🟦️.tsx:421` (person's Delete, removes bytes of its one target only), `⚡️host-effects/🎯️replay-shell-command-effect/🟦️.ts:226` (guest command, sent by the space home `delete-virtual-file-system-node`), `📤️document-transfer-tabs/🔶️scope/🟦️.tsx:278` (rollback of a failed keep, must keep bytes), `🎯️targets/🧊️wgpu/🗂️local-catalog/🟦️.ts:73`.
