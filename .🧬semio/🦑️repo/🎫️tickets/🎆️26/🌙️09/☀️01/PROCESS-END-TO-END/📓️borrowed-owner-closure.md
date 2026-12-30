# Borrowed owner source closure

The child source declared borrowed_owner and its test at paths absent from the live tree. The frozen prior child predates this API, so this was an incomplete concurrent source change rather than a source-scanner false positive. Created the missing modules with exclusive writes; the implementation borrows the exact type with Any::downcast_ref. The focused Rust test checks pointer identity, reference count, type mismatch and absence.

The test could not execute: the installed repo requested 3584 MB for rustc even with --light and the capacity gate could not admit it. repo limits rejected the newer checkout policy because the installed repo does not recognize crate.cfg.browser. A complete build and independent language-neutral comparison remain pending.
