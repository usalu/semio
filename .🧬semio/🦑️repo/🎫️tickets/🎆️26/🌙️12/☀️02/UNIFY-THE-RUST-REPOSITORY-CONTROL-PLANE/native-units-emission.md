# Native Units Emission

The public indexed WIT and Python `repo units emit bazel` paths now reuse the bounded Rust inventory and planner. They render the Bazel build file and each unit spec before opening the destination, then publish through the native run record. Both implementations read the same authored Bazel rule. The fast path preserves localized output, dependency order, Git selection, and cancellation. The existing command handles layouts outside the native inventory, language, or rendering limits.

The general units command can render Bazel through the same Rust worker as planning. The worker computes each required transitive source set using a reusable traversal stack and retains a single rendered result. It keeps declared ordering edges distinct from action dependencies. The existing command remains responsible for creating output directories and writing files, and Nx can reuse the native graph before emitting its established target format. When output or target normalization cannot fit the Rust boundary, the worker can still return a validated graph for the retained renderer.

## Public Timing and Parity

| Published fixture | Native | Retained | Verified result |
|---|---:|---:|---|
| Indexed chain of 500 WIT packages after both public commands could run | 0.695 seconds | 5.659 seconds | All 502 files were byte-identical. |
| Indexed chain of 500 WIT packages | 0.597 seconds | Interrupted after 119.6 seconds in the normal capacity queue | 502 files, including a 193,473-byte build file |
| Same indexed WIT chain with the retained handler under a separately issued Original | 0.603 seconds | 0.523 seconds, including startup | All 502 files were byte-identical. The retained handler itself took 178.6 milliseconds. |
| Admitted Go graph of 120 packages and 237 direct edges | 329.017 seconds | 147.700 seconds | All 122 files were byte-identical. The build file was 324,886 bytes. |

The WIT build file SHA-256 was `a2ce0950a651b96c23d7c6380ad6de64bcd35e2890dea5f5ca6ed18b7c6f6a6c`. The Go build file SHA-256 was `8125499ed0f496fff3cbf2cc35af630590db2ccd3cc2a5e6ec092a925e3046e9`. The public Go runs remained under their ordinary capacity policy. They spent 322.6 and 136.3 seconds respectively waiting at the capacity gate. The native Go planning and rendering worker took 366.2 milliseconds, and the retained build text renderer took 9.3 milliseconds after planning. These independently scheduled runs do not establish a Go speedup. The indexed public WIT/Python routes eliminate the Bun entry and its capacity wait by using the previously admitted bounded coordinator.

## Verification

The direct WIT and Python fixtures checked every generated spec and the full Bazel source against the retained implementation. WIT independently passed Python AST parsing, and its Git fixture retained indexed ignored files and untracked sources while excluding deleted and ignored untracked ones. Python used the configured compiler version in its toolchain and preserved Python action environment order. A shared Go fixture checked nested module identities, platform facts, physical overlays, dependency source closure, and refusal to read a foreign replacement. The three tests passed 29 assertions. Three emitter tests passed 96 assertions. The command publication fixture passed 12 assertions across Nx and Bazel. The ordinary public Go Nx command used the native plan to publish all four expected targets and specs in 4.59 seconds. The paired public Go test passed 18 assertions for Bazel and Nx, including exact spec bytes and independent Starlark syntax and dependency-source checks.

Interrupting the direct WIT emitter in the planner completed with status 130 in 5 milliseconds and left no standard output or destination directory. The pinned macOS CLI build and focused TypeScript check passed. The verified frontend was `f91f6234290af19e992eb9045497345b98cdeea84aa5df5c11d4fdfb2abae10b`. The source audit measured 16 planner files, 152,229 bytes, and 2,398 active lines. The CLI had 178 authored files and 18,110 active lines before its nine existing generated inputs. All existing source limits were retained. Native Windows and Linux execution remained unmeasured.
