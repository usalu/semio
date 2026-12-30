# German keyboard import cancellation

The existing ticket German journey covers menus, panels, and rename, but not a German import cancellation. The existing mounted import-cancel harness covers Block3D and Block5D in English using the genuine chooser and bounded-read probe. The optional `block-german-import-cancel` smoke combines those paths: it selects DE in the shell, asserts the accessible German command, invokes it by keyboard, selects an OBJ, waits for bounded-read progress, and activates the named German task cancellation with the keyboard. It compares both the complete JSON block export and projected mesh/instance membership before and after cancellation.

Use `repo tools exec --light python3 -- <ticket>/🐍️verify-pages-candidate.py <block-candidate> --scenario block-german-import-cancel --channel chrome`. This is optional and is not included in strict release promotion.

Current-source labels are `Netz importieren…`, `Netz oder Blockdatei exportieren…`, `Aufgaben`, and `{{task}} abbrechen`; the whole-block JSON format is the export command default. Scoped TypeScript passed `20261230T043753673Z-85677-jdco6b`; source label and optional scenario registration checks passed `20261230T043805612Z-88779-qcogm0`.

No browser or build was launched on this host. Keyboard selection, the cancellation race, localized control visibility, exact exported snapshot stability, and mounted behavior remain to be proven on the selected candidate.
