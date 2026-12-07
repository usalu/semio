# Wildcard tool discovery

The Rust package locator now sorts installation names once per wildcard traversal and builds each candidate path only as its consumer requests it. The TypeScript reference uses the same ordering and yields candidates individually. Both continue to visit explicit roots before wildcard installations. The order is the UTF-8 byte order of the installation name.

The shared fixture contains 512 installation names, created in reverse order. SQLite independently sorted them by their bytes. The allocation probe compiled the actual Rust iterator and counted the bytes requested through the global allocator while consuming one match and while traversing all names. Each number comes from a fresh process. The count includes directory enumeration, sorting and path construction, and excludes test setup. It measures cumulative allocated bytes rather than peak RSS or CLI startup time.

| Candidates consumed | Previous allocated bytes | Revised allocated bytes |
|---|---:|---:|
| 1 | 563,310 | 27,762 |
| 512 | 563,310 | 291,438 |

Both versions selected the same first and last paths. The Rust framework suite passed 8 tests and the independent TypeScript suite passed 40 tests and 149 assertions. The frozen macOS CLI `0ef4a22fdba5` matched its predecessor byte for byte for both text and JSON with a first match, last match, no installation, and an installation whose interpreter was unavailable. Detailed searches reported 1, 512, 512 and 512 wildcard candidates respectively.

## Command lookup and detailed inspection

The Rust resolver exposes ordinary command selection and detailed inspection separately. Ordinary execution, provider checks, nested interpreter lookup and text inventory now skip formatting search diagnostics. JSON inventory still records each top-level attempted location in order. When an interpreter is unavailable, ordinary lookup can stop after the first matching script because later candidates use the same interpreter. Detailed inspection still emits the entire search history. A package member path is composed once per locator and appended to each owned candidate buffer.

A failing fixture recorded five formatting calls while the output sink was absent. The change reduced this to zero. The full Rust domain suite passed all nine cases. A separate probe linked the real Rust resolver and ran each mode in its own process against 512 missing installations. After the iterator improvement but before package-member buffer reuse, ordinary lookup allocated 933,181 bytes and detailed inspection allocated 1,094,379. After buffer reuse those figures fell to 311,320 and 472,518 bytes. The detailed result contained all 515 attempted locations, including two explicit roots and the environment locator. These are cumulative allocator requests during a single resolution; they exclude process launch and test setup.

## Final public comparison

The final macOS CLI SHA-256 was `393b16821f012132a349d9f7e6a9677b54032e5fecdee5fcea7f88742f977f41`. For every scenario, five alternating pairs of full JSON outputs and five alternating pairs of full text outputs matched the prior binary exactly. All 515 top-level detailed locations were retained when applicable, counting the two explicit roots and environment locator. Text-mode medians improved across these four samples. JSON-mode medians varied in both directions under concurrent builds.

| Scenario | Prior / new text median (ms) | Prior / new JSON median (ms) |
|---|---:|---:|
| first | 49.76 / 41.56 | 72.26 / 58.07 |
| last | 47.25 / 45.66 | 118.65 / 90.01 |
| missing | 45.10 / 39.40 | 74.65 / 108.12 |
| missing-interpreter | 49.18 / 38.92 | 80.42 / 88.72 |

The 70-launch installation-layout matrix, bilingual registry and execution aliases, live tool pins, Cargo TOML oracle and closed-pipe output checks also passed. Locked source-envelope audits passed for macOS, Linux and Windows.

## Cross-platform physical regression

The final physical test drove ordinary command selection and detailed inspection against 512 installations in all four fixture states. A first macOS attempt inadvertently inherited the developer’s home Node installation for the missing-interpreter case. The final fixture gives the resolver its own home. All ten macOS registry tests passed. The physical regression also passed in 1.85 seconds in a disconnected ARM64 Linux 6.18.60 guest, executable `c4f68022ad5c0e1787e30fa97068f2b216dbc6b4eedf027fea4c53def396c07a`. The source and toolchain digests in the guest receipt matched the final verification inputs. The same Rust test suite cross-linked as a Windows AMD64 PE with SHA-256 `c1eed29b968c77732476ae2f3458424f90454c5874b0f42978ffde991497a7d0`. Windows runtime execution remains outstanding.

## Linux public inventory qualification

The current ARM64 Linux public CLI compiled in 4m06s after explicit target C toolchain selection. Frozen SHA-256 `0bc9e95f3ad12540d3873e21a81320b9e0fa3456a346dfae527dcd34c7d03aca` passed all eight combinations of early, late, missing and missing-interpreter lookup in English and German against a real Linux 6.18.60-0-virt aarch64 guest. Each combination exercised JSON diagnostic order and localized text output, 16 public invocations in total. All four selected source witnesses matched before and after compilation. The older Linux binary independently passed the same 16-invocation harness. This verifies public inventory on ARM64 Linux.
