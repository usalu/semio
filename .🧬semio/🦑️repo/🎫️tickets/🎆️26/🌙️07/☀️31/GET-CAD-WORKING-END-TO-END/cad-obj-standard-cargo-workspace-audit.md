# Standard OBJ Cargo workspace

The active standard `repo test-file` invocation selects package `semio-framework-mesh-engine` and integration target `obj_codec`. The owned Cargo child received an explicit `--manifest-path` for the framework workspace inside its immutable snapshot. The mesh engine crate manifest also names that workspace with `workspace = "../../../.."`. The different outer command lines therefore provide no evidence that the file route used the repository root workspace.

The standard trace showed 189 distinct compiled crate names at the first scan, despite the earlier scoped OBJ laws passing through the same shared Cargo store. A useful next cache analysis is to compare per-unit identity, features, toolchain, and snapshot dependency inputs from the two owned executions. The current trace does not show which inputs caused the misses. The standard file result remains pending.

The terminal standard run passed all three OBJ assertions on `sha256:d75ded59c685`. Repo reports all 77 used files unchanged. Its native tally is authoritative for resource usage: 197 units total, with 89 local cache hits, 3 fleet fetches, 64 local compiles and 41 compiles offloaded. The preceding 189 figure counted distinct `Compiling` lines, which does not measure work performed by the local compiler.
