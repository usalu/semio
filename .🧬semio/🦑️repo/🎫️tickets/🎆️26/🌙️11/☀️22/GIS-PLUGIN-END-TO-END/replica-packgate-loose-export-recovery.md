# Replica Packgate Loose Export Recovery

The repo installer failed compiling replica-engine with E0432 for `semio_framework_replica_packgate::loose`. The immutable source cut `/Users/ueli/.lv/o/3f08/c/04d56bfc57e5` and live tree had identical packgate root and loose implementation files. Both contained the loose implementation and its tests, but the crate root did not declare the module.

The packgate crate root now exports the existing loose module at its existing path. No protocol, data, or implementation changed. The existing loose tests exercise shared language-neutral fixtures and compare pack index membership against Git's show-index; a drain test also calls Git fsck. The failed installer is the pre-fix compiler reproduction. No tests or rebuild were started during this investigation; the coordinated build must validate the current source, including the newly reachable loose tests.
