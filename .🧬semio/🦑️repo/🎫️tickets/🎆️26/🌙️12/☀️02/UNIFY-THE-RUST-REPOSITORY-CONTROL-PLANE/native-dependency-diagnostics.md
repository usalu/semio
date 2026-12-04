# Native Dependency Diagnostics

`repo dependencies` publishes, locks, or ensures dependencies. All three commands can change the checkout or store. The existing read-only command is `repo doctor --only=dependencies --facts`. Its dependency probe now uses Rust to collect the generation facts. The doctor still owns the shared image lease, timeout, report analysis, locale, and exit status.

The previous probe resolved the lease through the machine-state policy and independently read a mount under the checkout. Selecting a private machine state could therefore read the live checkout under a different lease. The shared lease callback now supplies the exact image directory to its reader. The regression test demonstrates the difference when the checkout mount exists and the selected private mount is missing.

The Rust worker uses the existing anchored filesystem reader, publisher pointer schema, canonical SHA-256 seal and filename, package manager descriptors, and doctor result schema. Its bounded read checks generation presence, ready markers, newer source input timestamps, retired generations and unreferenced generation counts. It refuses torn or forged pointers, nonportable scopes, expired work, and image replacement during observation. The bridge keeps the shared lease until the bounded child settles, including on cancellation. The raw TypeScript reader remains the independent reference when running the doctor without a native executable.

## Verification

- The pinned macOS arm64 integrated binary `🗑️generated/dependency-facts-final/repo`, SHA-256 `3f9904e79977c62767ed5a6bb84ffa0b5b97bd8557d178bbf6c65dfa16c7d653`, ran the actual public diagnostic and emitted the same six scope rows and aggregate values as the retained public baseline.
- `verify-dependency-doctor.ts` exercised empty state, three neutral scope states, an orphan and an unready generation, genuine sealed publication, Bun and npm input names, invalid frames, tampered pointers, scope traversal, a symlink substitution, and child cancellation with verified process exit. The reference TypeScript probe, literal language-neutral expected facts, and Ajv independently agreed on the successful cases. The optimized worker passed the same fixture.
- Three existing and added dependency and image-lease tests passed, including a busy exclusive image lease and a relocated machine state. The scoped TypeScript compiler completed with zero diagnostics.
- Locked MSVC x64 and Linux musl aarch64 source graphs each passed 358 physical closure checks. The leaf consumes 8 files, 91,232 bytes and 211 active lines. On MSVC the CLI library stays below its existing limit at 188 files, 3,134,337 bytes and 18,001 active lines. Runtime evidence is from macOS.

## Public timing

Seven interleaved calls used the same optimized public frontend, with the retained implementation or the exact optimized Rust worker connected to the existing doctor port. The retained median was 122.33 ms end to end and 12 ms for the probe. The native median was 125.38 ms end to end and 20 ms for the probe. The native path adds a process launch and now validates sealed pointers and bounded physical paths. The implementation is a custody and correctness improvement, and these measurements do not show a speedup.

The benchmark and physical audit inputs are retained as `benchmark-dependency-doctor.py` and `remap-dependency-audit-cfg.py`. Execution logs and profile data are in `🗑️generated`.
