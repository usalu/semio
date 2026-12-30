# 🗑️ Dropped: commands read a local copy of the mesh state

Do not apply `mesh-local.patch`. Turn 7 (`ports/command-speed`, `ensure_beside`) already moves the look at the fleet store into a detached
process, so no command waits for the store volume. The patch overlaps it in the same files and no longer applies after turn 7. It stays as a
record; its mesh ensure crate passed 10 of 10 tests and its Python oracle 37 checks before it was dropped.
