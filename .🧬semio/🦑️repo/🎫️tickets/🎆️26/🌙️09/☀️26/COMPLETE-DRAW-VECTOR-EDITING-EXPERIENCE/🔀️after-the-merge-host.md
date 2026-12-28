# 🔀️ After the merge: our TypeScript and host changes (27 December, about 04:50)

Compared: `~/semio-draw-backup-2026-12-23/tree-0257-before-merge` against the live tree. Read only; nothing was put back or applied.

## Result

- **Nothing of ours is missing** from the data-loss areas (store, import, outbox, export): each text no longer found literally is there in another form (a) or was extended by the other side (b). The count of 03:42 (durability 0 of 9, tool-choice 3 of 16) is out of date: the files were rewritten at 04:17.
- One small thing **missing** (a page title, not data loss) and one **red law**, below.

"Edits" counts TypeScript and JSON edits of a list; "before" and "now" count those whose new text is found literally. A later list often rewrote an earlier one, so "before" is below the total. (a) there in another form, (b) solved differently or extended by the other side and as good, (c) missing, (d) theirs is better. One (c), outside data loss.

## Against data loss

| List | edits | before | now | per file |
|---|---|---|---|---|
| `browser-store-lane` | 42 | 35 | 33 | (a) `💾️saved-state` rewritten around the same codes; (b) `📁️folder/✍️write` extended with a browser-folder backend, folder images kept |
| `browser-store-durability` | 11 | 9 | 7 | (b) same folder backend; images port and the failure codes 423/507 added around ours |
| `browser-store-session` | 20 | 15 | 15 | as before |
| `browser-store-library` | 13 | 4 | 4 | as before |
| `browser-store-topbar` | 11 | 6 | 5 | (a) `artifactKinds` type narrowed |
| `browser-store-fixes` | 4 | 3 | 3 | as before |
| `e4-storage-limit` | 16 | 16 | 14 | (a) |
| `import-kept` | 8 | 7 | 6 | (a) |
| `command-opening` | 8 | 8 | 6 | (a) dropped files now carry a tree argument |
| `export-owner` | 14 | 12 | 11 | (a) the export effect returns its notice |
| `e4-import-and-export-size` | 12 | 12 | 9 | (b) their export effect includes the "too large to reopen" sentence |
| `lost-gesture` | 18 | 13 | 12 | (a) |
| `document-switch-turns` | 7 | 7 | 7 | as before |
| `refusal-shell` | 10 | 10 | 10 | as before |
| `commit-hold` | 10 | 8 | 8 | as before |
| `after-picture-fixes` | 1 | 1 | 1 | as before |

## The rest

| List | edits | before | now | per file |
|---|---|---|---|---|
| `tool-choice` | 17 | 16 | 12 | (b) their switch effect passes `answeredSeq` and adds `utilityAnswerIsOvertakenV1` after our rule |
| `type-ahead-keys` | 20 | 20 | 18 | (b) `🎯️keyboard-cursor` rewritten by them, reading the meta records with our reader |
| `utility-group-labels` | 6 | 5 | 1 | (b) merged: the utility's declared label, else the app's `utilityGroups` |
| `layer-buttons` | 7 | 7 | 7 | as before |
| `new-drawing` | 22 | 21 | 16 | (a) |
| `undo-truth` | 21 | 21 | 18 | (a) |
| `language-switch` | 5 | 5 | 3 | (a) |
| `fresh-history` | 9 | 4 | 3 | (b) their notice component times its own dismissal |
| `nudge-hold` | 13 | 11 | 10 | (a) |
| `once-per-press` | 6 | 6 | 5 | (a) |
| `archive-load-pace` | 4 | 4 | 3 | (b) `unthrottledPause` |
| `e4-busy-sign` | 7 | 7 | 7 | as before |
| `static-site` | 4 | 4 | 2 | (c) the page title, see below; the shard worker part is (b): packed cores around our memory maximum |

## One thing missing (c): the page title

`🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` is now a shim; the builder is `📦️release.ts` beside it (it arrived at 04:45, one hour after the shim: for that hour every build from the live tree failed on the import). It titles every page `semio · os`; ours was `semio · <plugin>` (`static-site` #1.1). Not data loss. Ready, not applied: `🧾️edits/static-title-after-merge.json`. Whether the rest of the old builder's static-site behaviour survived their rewrite is visible only by a site build.

## Red law: `input-funnel/🧪️tests/🚪️guest-callers`

The merged tree calls into programs from places the law does not name: `📦️archive-byte-references` and `🔗️linked-artifact-source` (both load into a program they create for the purpose), the transfer scope (one more archive load and one `handleAction`, for a new document), and the export button in `🏛️ShellHost/🟦️.tsx`. None looks like a way around the commit order, by reading only. Ready, not applied: `🧾️edits/guest-callers-after-merge.json` (three anchored edits of the law's fixture; the owners of that code should confirm the reasons).

## Checked by running (bun, 04:44)

Green: browser store 15, storage limit 6, document switch 5 + 6 + 7, lost gesture 2, tool choice 2, canvas meta 2. Red: guest-callers (above). Not run: any type check, any vitest law, anything in a browser. `secondaryPresses` of 27 December is still in `CanvasLayerRecord`.

## Correction (16:20)

`lost-gesture` is not wholly (a): the live `🗂️layers-session` line 825 no longer asks `toolChoiceV1.meant()` (the tool chosen since the last release); `meant()` is gone from the tree. The "not drawn" notice now judges only by the tool the picture names.

## Note from RASTER-PLUGIN-END-TO-END (28 December): `guest-callers` is still red in live

Two call entries differ from the law's fixture; both look like this ticket's work, so the fixture was left to its owner:

- `📤️document-transfer-tabs/🔶️scope/🟦️.tsx`: `exportDocumentArchive` is called twice, the list says once. The second is the `save` port of the replace-document question (`supersedeGateV1(...).connect`).
- `📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`: `openNaturalFile` 4 instead of 3 and `saveNaturalFile` 1 instead of 0, from the Mod+O and Mod+S keys (`🧾️edits/save-and-open-keys.json`).

All three run from a person's own key press or answer, so none goes around the commit order (read, not tested). `🧾️edits/guest-callers-after-merge.json` predates the key edit; check that it also covers these.
