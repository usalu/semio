# Issued Slab Ear Probes: XM

XM extends XI's source-bound initial ear owner with genuine warm `Probe` turns. The existing clipper exposes the current corner and probe indices; the owner checks the issued source, ordinal, private row version and unchanged clipper state, then funds up to six indexed row reads and scalar snapshot entries. The XC preview runs the exact warm step. Only a plan with zero storage edits may replace the retained clipper state. An edit-bearing plan or a different clipper phase returns `Blocked` without publishing a triangle or changing links. Snapshot entries and their state stamp retire individually before the next probe or when the owner closes.

The staged House regression compares each issued advancement with direct warm `EarClipper::step` using storage that panics on writes, checks foreign/wrong ordinal refusal, and checks that the first blocked transaction leaves the clipper unchanged on repeated attempts. It pins 92 edit-free probes. Neither this Rust regression nor a build was run.

An independent JavaScript walk reconstructed the House's 95 flattened points, found initial corner cross product 80, then followed 92 non-writing probe transitions to node 94, where the warm algorithm requires a triangle append and unlink. This is a geometry cross-check, not execution of the staged Rust.

No storage-edit transaction, triangle output, cap mesh or IFC publication is implemented. The private row version stays zero because this owner still has no row mutators; future atomic edits must implement and validate real version changes. XM builds on XI/XA and XC; no Cargo or live-source edits were made.
