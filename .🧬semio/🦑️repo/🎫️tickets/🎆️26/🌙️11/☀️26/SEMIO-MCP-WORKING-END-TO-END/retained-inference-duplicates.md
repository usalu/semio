# Retained Inference Duplicates

The managed native Rust build reported duplicate retained inference module and export declarations, and a duplicate workspace field initializer. The live sources contained two identical module/export blocks and two equivalent default initializers. Removed the later block and initializer, preserving the original module, both public exports, and the original field initialization.

A focused SQLite-backed source guard first observed counts of two for each and then passed one test and one assertion with counts of one. No duplicate compiler was started; the managed Rust build remains the integration verification.
