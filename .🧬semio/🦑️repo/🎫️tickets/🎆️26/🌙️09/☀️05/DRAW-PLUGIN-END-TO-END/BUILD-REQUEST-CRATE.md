# Build Request Crate Boundary

The standalone build-request crate previously imported its launcher context through a parent module and kept its request API parent-visible. It now imports the declared launcher-context dependency directly, exposes the functions and types used by native callers, and the CLI facade re-exports the crate for its existing command modules. Reinstall remains owned by the same crate.

The actual manifest gate `crateRootEscapesV1` accepts the repaired source. Compilation was not started in parallel with the ongoing native test; compilation and integration remain to be verified by that test.
