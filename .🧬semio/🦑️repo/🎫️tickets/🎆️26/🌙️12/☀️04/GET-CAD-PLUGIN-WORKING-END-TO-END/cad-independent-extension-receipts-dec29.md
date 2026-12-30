# CAD extension release artifact custody, December 29

At 16:24 UTC, no independent matching release artifact was verified for Building, Energy, Structure or Shape. Reuse requires a successful managed receipt that identifies the exact package, the `release` build mode, the `wasm32-wasip2` target and the current standalone Cargo.lock provenance.

The two-day local run index yielded one matching managed release build record, `20261229T111034022Z-23006-xzdx04`, which exited with status 101. The other matching index entries were read-only ecosystem inspections. The ten named Cargo captures inspected in this ticket all exited unsuccessfully. The 14 designated result directories in `🗑️generated/cad-fleet` were empty. The running Building compiler's direct release output had no Wasm at the check. Individual files and run details appear in local repository run records `20261229T162339326Z-80567-6bu66d` and `20261229T162436823Z-28512-n1vnrm`.

The process inventory identified the existing Building compile and Core capacity wait. The current Fleet runs and local process evidence did not identify a separate live CAD compilation. The previous `cad-extension-retained-wasm-custody-dec28.md` covers the named historical private pack roots.

| Extension | Current Cargo.lock SHA-256 |
| --- | --- |
| Building | `feb9ed76da4a10c1a1e3a646cfde95a0bf6e07d5ae653cc65213c2a4fd3e9fef` |
| Energy | `bf6511fc4d3c52781d279ddbe6d17accff3e5fd648c6d8127a792693a17793c4` |
| Structure | `0cd6e549ad26e4bfe3a190ea4380b767b8c49927603c70f65536a989274ef6ed` |
| Shape | `25df26139ac88c4b28775392d3e214c443c9e7409af32f359ea20750959b813b` |
