# German keyboard import cancellation

The existing ticket German journey covers menus, panels, and rename, but not a German import cancellation. The existing mounted import-cancel harness covers Block3D and Block5D in English using the genuine chooser and bounded-read probe. The optional `block-german-import-cancel` smoke combines those paths: it selects DE in the shell, asserts the accessible German command, invokes it by keyboard, selects an OBJ, waits for bounded-read progress, and activates the named German task cancellation with the keyboard. It compares both the complete JSON block export and projected mesh/instance membership before and after cancellation.

Use `repo tools exec --light python3 -- <ticket>/🐍️verify-pages-candidate.py <block-candidate> --scenario block-german-import-cancel --channel chrome`. This is optional and is not included in strict release promotion.

Current-source labels are `Netz importieren…`, `Netz oder Blockdatei exportieren…`, `Aufgaben`, and `{{task}} abbrechen`; the whole-block JSON format is the export command default. Scoped TypeScript passed `20261230T043753673Z-85677-jdco6b`; source label and optional scenario registration checks passed `20261230T043805612Z-88779-qcogm0`.

No browser or build was launched on this host. Keyboard selection, the cancellation race, localized control visibility, exact exported snapshot stability, and mounted behavior remain to be proven on the selected candidate.

## Installed proof and live source recheck

The mounted test now targets the exact German import option through the combobox's active descendant. The palette starts on the first enabled option and ArrowDown moves to the next ranked result. The revised keyboard journey advances only until the target is active and then presses Enter.

Chrome opened the Block3D chooser from the exact German option on installed receipt 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d. The installed importer read the whole 800,033-byte OBJ via Blob.arrayBuffer. The test did not reach a pending second chunk to cancel and stopped before the Block5D journey. Browser diagnostic run 20270101T104059193Z-20507-vkpjjn recorded the whole-file read with no page error.

The independently run live-source importer passed pending-read abort, multiple reads bounded to 262,144 bytes, monotonic progress, exact GLB pass-through, and the Three.js fixture in 20270101T104129259Z-21101-sx2s5v. The fresh production artifact must still demonstrate the bounded German import cancellation in both mounted Block3D and Block5D.
