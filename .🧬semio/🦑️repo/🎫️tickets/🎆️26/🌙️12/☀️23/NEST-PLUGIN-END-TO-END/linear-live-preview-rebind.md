# Linear drag preview after peer edits

The canvas preview formerly required the entire current linear plan to serialize exactly as the captured plan. The mutation guard intentionally allows independent edits to the gap or other elements when the dragged element and curve remain unchanged. Consequently a valid staged or placed drag could keep streaming and commit while its canvas preview vanished after an unrelated peer edit.

The preview now calls the same captured-source guard and projection used by the mutation, retaining unrelated current fields and rejecting changed curve or grabbed element. The existing SQLite-backed extracted-source driver passes added comparison of preview with the guarded edit under a peer gap change and rejects a stale grabbed element. The editor-model fixture regression covers the same staged case. `repo limits` reported zero over; the 2D main crate is 261,589 / 262,144 source bytes. The managed workspace build was not run during the concurrent release.
