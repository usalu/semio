# 🪶️ c-5: no whole-document serialisation per command or poll (patch only)

`c-5-no-full-clone.patch`, `patch -p1 -F0` at the root, after `c-2-keep-by-revision`. **Nothing compiled or run**; applies with `-F0`, edited Rust parses. `apply-c.sh` lists `2d:c-5-no-clone?`, not this file name: it is skipped until the list is renamed.

## Changed

- Poll and hop digest: the store's content revision (plus the selected generation and the provisional generation), not the JSON of the graph.
- Generation preview host: values are set on the widgets of one copy; before: serialise, patch JSON, parse.
- Counter `document_work() { serialisations, copies }` in the 2d model crate, counted in `with_host`, `host_with_session`, the provisional overlay, the generation preview host and the graph payload build.
- Law `a_parameter_change_neither_serialises_nor_copies_the_document` (fixture `🧮️document-work`): three slider samples of one press, 0 and 0. The poll digest takes no document at all. No third-party oracle.

## Behaviour difference

The document preview is now owed an evaluation when any committed content changes, a generation rename included (before: graph changes only). The evaluation is unchanged then, so no refresh follows. Undo relies on the revision differing from the last evaluated one.

## Still copies the whole graph (counted, not removed)

- `flowEvalTick`: `host_with_session` gives each evaluation host its own copy; a slider drag also copies once per hop for the provisional overlay.
- add, remove, connect, reorganize, structural `nodeGraphEdit` (including `setNodeParam`): `with_host` builds a host to derive the events.

Removing these needs a host retained per session and patched by events, or a host that borrows the graph: a flow framework change that 3D shares. The events the commands publish are already leaves.

## Review 2026-12-23

No change to the patch; nothing compiled or run. Checked: every caller of `target_digest` and `generation2d_preview_digest`; hop (`operation.canonical_base_revision`) and poll (`render_operation`) both read `store.content_revision()`; the poll view holds the committed snapshot, as before, so time travel is unchanged; the direct widget patch matches `apply_generation_values_to_host_snapshot` (slider, note, image).

Undo/redo: an equal revision means equal content, so a skipped evaluation is never stale; undo gives a new revision (redo stack) and is evaluated once. A rename costs one evaluation whose unchanged result publishes nothing. `apply-c.sh` lists the current file name.
