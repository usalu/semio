# Native Go Overlay Preparation

The ordinary `repo units plan --for=go` command now prepares canonical compiler overlays in the same Rust worker that builds the unit graph. It obtains the authored layout through the existing taxonomy authority and retains the command’s Original and registered Go tool queries. The worker combines the selected Git or replica inventory with physical compiler inputs so ignored canonical source members and cases remain eligible. It visits shared replacement modules once and keeps primary modules’ test sources separate from source-only replacement modules.

The worker bounds directory entries, modules, per-file and cumulative header reads, and path length. It verifies physical paths before observing bytes, preserves package-owner cases and detects collisions with authored files. A replacement path outside the selected root, unsupported physical ancestry, or an exhausted bound returns control to the existing owner. Go compiler version and environment probes retain their existing admission. Go build and test execution still use their current owner.

## Public Parity and Timing

| Checkout fixture | Native scan and graph | Retained scan and graph | Public elapsed, native and retained |
|---|---:|---:|---:|
| 20 modules sharing a 1,000-directory replacement | 242.7 ms | 888.7 ms | 7.950 s and 5.265 s |
| 40 modules sharing a 2,200-directory replacement, native first | 306.3 ms | 2,542.1 ms | 8.862 s and 6.968 s |
| Same larger fixture, retained first | 285.8 ms | 2,919.6 ms | 5.177 s and 8.300 s |
| Checked-out repository YAML scope | 73.0 ms | 218.1 ms | 4.766 s and 5.231 s |

Each public pair produced identical JSON on standard output and in the plan file. The 21-unit digest was `41f4f71ff1c391f5316e8e3b6319ce5985ea01bdfbcc087af38c2ea31cec8781`. Both 41-unit comparisons produced `ba4af6e6bbda8e30ebdf08f761a32a3f32b2512a9aa9db4938e93d766bb32517`. The real YAML scope produced `65cfed2fe74d48ad48261463b11591a2f934b07bb7e7474a0e75418baee0cb00`. Source capture took 1.95 and 3.29 seconds in the first two native invocations. It took about 0.12 seconds on both sides of the reversed comparison. Preparation was faster on all pairs. End-to-end results depend on the source snapshot and capacity work around the worker.

The shared Go fixture checks nested members and independent modules, unlisted cases, host adapters, canonical owner cases, source-only replacements, path refusal, and collision refusal. Both worker tests passed 17 assertions. Eight unchanged taxonomy and Go-toolchain tests passed 79 assertions with independent Ajv, SQLite, or the real Go toolchain. TypeScript checked the five changed modules. Interrupting the active public Go worker on the post-extraction frontend returned status 130 in 259 milliseconds with no output or plan file.

## Cargo Source Admission

The bounded worker wire and physical source reader now belong to the existing Rust unit planner Cargo package, as does the replica unit inventory. The CLI retains the registered entrypoints, cancellation, pipes, process custody, and every build-script output mount. Moving these sources reduced the current macOS CLI closure to 178 authored files. The planner’s closure measured 24 files, 239,726 bytes, and 3,031 active lines under its existing 32-file, 262,144-byte, and 4,000-line caps.

The production source admission function read the selected real Cargo CLI, planner, and build-script units through its no-follow reader under an issued Original. The two-package check used the current pinned Cargo graph, retained the actual build-script dependency, and checked all nine physical Cargo build outputs. The CLI totaled 187 files, 2,999,692 bytes, and 18,263 active lines against the existing ceilings of 192 files, 3,145,728 bytes, and 18,500 lines. All four focused tests passed on the post-extraction frontend `7c338ee7ffe52b672761968fc9f7ea82cc5d78f6b0cf40aeea147eae85636050`, and the ordinary YAML command reproduced its exact graph and output on that executable. The timed comparisons used the earlier integrated Go preparation frontend `fed4a7d4264a0c0f094e15574f087b91b8c714c2d5f96491fa64eba56e73134e`. Native Linux and Windows execution of this change remains unmeasured. [Source admission verifier](verify-unit-extraction-admission.ts)
