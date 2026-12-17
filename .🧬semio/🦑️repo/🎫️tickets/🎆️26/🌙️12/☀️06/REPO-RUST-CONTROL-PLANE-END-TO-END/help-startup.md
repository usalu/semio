# 🕐️ CLI Help Startup

The native help fast path parsed the selected operation descriptor and formatted the localized help page on every request. The Cargo build now emits complete operation and subcommand pages from the authored catalogue. Runtime selection returns a static string. The assembled root page also lives in static storage, with the original build-only root page exposed as a byte-aligned prefix for nested workspace help.

Locale resolution, option handling, scoped help routes, syntax errors, and unknown-subcommand fallback retain their existing dispatch behavior. The generation uses the same Rust formatter relocated to the existing catalogue compiler. The independent Bun renderer checks the shared English and German snapshots and the new neutral request fixture. Its three tests passed. The existing SQLite oracle also passed, independently extracting the same example commands in both languages. The 232 operation and subcommand pages account for 779,689 bytes of uncompressed text before linker optimization. This trades embedded data for avoiding JSON parsing and formatting at invocation.

## Installed Baseline

macOS arm64, 30 measured calls per case after two warm-ups. Wall measurements include process startup and output capture. With profiling enabled the fast phase is reported at 0.1 ms resolution. Other repo workloads were running on the host.

| Command | Median wall without profile | Median wall with profile | Median fast selection |
| --- | ---: | ---: | ---: |
| `repo --language=en --help` | 11.155 ms | 25.211 ms | 0.300 ms |
| `repo bench latency --language=en --help` | 11.353 ms | 12.990 ms | 0.400 ms |
| `repo cache clear --language=de --help` | 12.011 ms | 12.119 ms | 0.400 ms |

The adjacent `help-bench.py` benchmark accepts baseline and candidate repo binaries and checks that each binary produces stable output across repeated calls. It reports byte parity with wall and phase timings, and exits nonzero if the binaries disagree on any sampled help page.

## Isolated Rust Verification

The pinned Rust compiler built the changed catalogue generator and compiled the emitted Rust pages with optimization. The harness linked the existing prototype dependency artifacts, including serde_json. The resulting program matched all 234 English and German pages byte for byte against the independent Bun snapshots. It also checked the compiled dispatch for a known flag, an unknown operation, and fallback from an unknown subcommand to its operation page.

| Operation page | Parse and render per call | Static lookup per call |
| --- | ---: | ---: |
| `bench latency`, English | 48.462 µs | 8 ns |
| `cache clear`, German | 44.695 µs | 9 ns |

Each Rust measurement used 20,000 iterations with the operation inputs and outputs passed through `std::hint::black_box`. The former path parses a serialized operation descriptor with the shared catalogue already loaded, then runs the same formatter now owned by the build generator. It excludes process startup, argument and language resolution, and writing to stdout. The measurement isolates the work moved to compile time.

## Full CLI Verification

The local repo Cargo gate initially refused the focused Rust suite and release build because the host was below its 8.0 GiB admission threshold. The cache investigation reclaimed inactive relink staging data. After admission the first release build reached the CLI's dependency graph and stopped on scheduler identity with Rust error `E0432`. Cargo had resolved the graph before the live filesystem-workspace dependency was added. The single replay reused the warm lane with the corrected manifests. It finished the optimized build in 9 minutes 53 seconds after memory admission and observed 575 units. The executable SHA-256 was `87c593403131869d89accd01d59cf161bf027ae5bcc34c11dab567827b053140`.

The paired process benchmark invoked the installed immutable frontend and the newly linked candidate directly, alternating their order. Each case had two warm-ups and 30 measured calls per binary. All three stdout hashes matched exactly. The fast selection column comes from the CLI's phase profiler and has 0.1 ms resolution.

| Command | Installed wall median | Candidate wall median | Installed fast selection | Candidate fast selection |
| --- | ---: | ---: | ---: | ---: |
| `repo --language=en --help` | 13.495 ms | 12.906 ms | 0.100 ms | 0.100 ms |
| `repo bench latency --language=en --help` | 13.203 ms | 12.710 ms | 0.500 ms | 0.100 ms |
| `repo cache clear --language=de --help` | 13.498 ms | 12.089 ms | 0.500 ms | 0.100 ms |

The repo controller retired the complete release lane after these paired calls and before the all-pages executable pass could run. The focused Cargo test suite also remains unrun. The isolated Rust check verifies all 234 compiled pages against the independent snapshots, and the paired benchmark verifies the three representative commands through the actual executable.
