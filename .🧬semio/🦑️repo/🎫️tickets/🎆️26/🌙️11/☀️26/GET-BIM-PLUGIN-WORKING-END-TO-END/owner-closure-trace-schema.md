# Owner closure trace schema

Graph admission derives its bounded trace limits from `$defs.ownerClosureTrace` in the admission schema at module initialization. The live schema lacked this definition, causing the Build tool to fall back to its stored generation. The exact module import failed in run `20261227T014151418Z-43773-tdn1bd`, and the focused regression reproduced the same error in `20261227T014409619Z-52811-x8l2r5`.

The definition was recovered from the authored admission schema on fleet peer `g1-m11` (complete peer schema SHA-256 `31d10fe282a1e0c6ab1d9ec45390de9f3e6d42b5e8da15bce8cab795ae62551d`). Only the missing definition was restored. It declares the existing trace shape and bounds: eight top entries, five unique paths per entry, and 256 characters per path.

The exact import succeeded in `20261227T014426645Z-53629-d72rk7`. The neutral trace vectors were checked independently with Ajv, including boundary and malformed cases; together with the existing graph closure selection tests, seven tests passed in `20261227T014426651Z-53630-rxz8o9`. No graph cache, running service, or live maintenance operation was changed.
