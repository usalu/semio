# Linux and Windows: patches 7b, 7c, 11, 11a, producer half, 11b

23 Dec. Read on macOS. No Linux or Windows machine was used. Repairs and cases: `12-platforms.patch` (`patch -p1` from the repository root).

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `B` = `L/🏗️build`, `C` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli`. Line numbers are those of the live files before patch 12.

"Read" means found in the code only. "TS test" means a TypeScript test on this Mac shows it, with Node's `win32` path rules. No Rust was compiled.

## Faults, repaired

| Where | macOS / Linux | Windows before | Sure | Case |
| --- | --- | --- | --- | --- |
| `B/🕸️graph/🧱️native-stage/native.rs:88` `resolve` | correct | `C:\…` was taken as relative and got a `/` in front, so `bind` answered "Source escapes workspace" for every owner script. The native producer fails on every crate, and the `7b`/`7c` plans decline each as `declaration`. Older than these patches; `11a` and `7b` call it | read | `resolutions` rows; expected values are Node's (TS test) |
| same file `:105-106` program name | correct | `C:\Tools\bun.exe` was not seen as a runtime (`node.exe` likewise), so its script stayed unbound. `myrepo.exe` counted as `repo` | read | `windows.scripts`; `bindings` rows |
| same file `:116`, `:143` letter case | exact | a script path in another case than the checkout "escapes" it, or is written with `..` segments | read | row "another case below the checkout" |
| same file `:138` absolute word | correct | the host's `Path::is_absolute` decided; `\x` was not absolute, unlike in Node | read | the workspace spelling decides now |
| `B/📤️arguments/🟨️.mjs:72` other drive or share | cannot happen | `./E:/…` in a process-wrapper command | read | `windows.foreign` |
| `C/🏃️script-runtime/🧪️tests/declared-dependencies.test.ts:74,115` | passes | `posix.relative` on `C:\…` paths: the test fails | read | the bindings run under both path rules |

The path rules now follow the spelling of the workspace (drive or share: Windows), not the host, so this Mac tests both. `bindBuildCommandV1`, `portableScriptWordV1` and `portableBuildCommandV1` take the rules as an optional last argument.

## Untested differences, now with a case

| Where | Behaviour | Case |
| --- | --- | --- |
| `B/🗂️queries/direct_engine.rs:210` `host_line` | the platform came from `cfg`, so only this host's line was checked | the platform is an argument; all six printed lines are compared |
| action key of a wrapped task | the `platform+arch` line is an input (`nx.json` `sharedGlobals`), so an entry made on one platform is not found on another. Intended | the six lines give six keys (Rust; TS test) |
| owner command text | same text on POSIX and Windows checkouts (drive, verbatim `\\?\`, share) | `two-checkouts` `windows` rows (TS test) |

## Differences left as they are

| Where | macOS / Linux / Windows | Verdict | Sure |
| --- | --- | --- | --- |
| `B/🕸️graph/🔐️authority/📋️sources/memo.rs:24-42` used by `derived_rows` (`7b`) | memo on unix; on Windows never | correct but slow: each plan with dependencies reads and derives every owner's documents again. Not measured | read |
| `L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs:6`, asked by `nativeOwnerCallerHoldsV1` | the compare is case-sensitive; Windows paths are not | possible fault: if the wrapper spells the root in another case than the engine, it answers "Original native caller command refused". The TypeScript issuer goes through the same check. Not changed: it is a security check | unsure |
| `B/🔧️tools/🐙️semio/🚀️exec/🦀️.rs:99` `{workspaceRoot}` in a shell line (also TS) | Windows fills in backslashes, which a portable shell may read as escapes | outside these patches; `owner-commands.md` says "forward slashes", the code does not do that. Wrapped commands no longer use the token | unsure |
| `B/🗂️queries/direct_engine.rs:191` `built_for` | Mach-O / ELF / PE header; a script shim or universal binary runs the line | intended | read, header rows exist |
| `C/🧰️tools/🦀️.rs:107` `located_tool` | on Windows the launcher folder enters `PATH` in `\\?\` form | harmless | read |
| `B/🗂️queries/direct_envelope.rs` envelope in an environment variable | Windows allows 32,767 characters per variable | same as TypeScript | read |
| `C/🏃️script-runtime/selected_source.rs:643` `joined` | an absolute script path is declined on every platform; `C:/…` declines later as `script-absent` | harmless: a decline, and `11a` writes relative words | read |
| `selected_source.rs:903` script and import existence | macOS and Windows ignore letter case, Linux does not; the producer match is case-sensitive | a wrongly cased import of a generated file is missed on macOS and Windows and declined on Linux. TypeScript does the same | read |
| `selected_source.rs:99` one hard link | a hard-linked source declines | harmless; the walk does not enter `node_modules` | read |
| `selected_source.rs:941` mtime against the start time | Linux file times are coarser; a container and its host may disagree on the clock | rare missed change in a window of milliseconds, or a needless `changed` decline. The recheck before a run compares content digests | read |
| input paths and digests (`git ls-files`) | case-only renames and composed/decomposed names can differ between machines | another key, never a wrong hit; `.gitattributes` fixes line ends to LF | read |
| output digest `x` bit | Windows has none | another dependency digest across platforms | read |
| exit codes | a child ended by a signal gives 1 on unix | same rule as for any failure | read |
| `direct-owner.rs:168` cancel test | unix only | process-tree end on Windows is unproven | read |
| `count-processes.sh`, `wrapper-proof.sh` | need the macOS sandbox and `sh` | the two `11b` proofs do not exist for Linux or Windows | read |
| environment names | Windows ignores case in `std::env::var`; TypeScript's copied environment does not | matters only for a name spelled in another case | read |

## Checked

TypeScript, pinned Bun, in a scratch mirror (changed files real, everything else linked):

| Test | Result |
| --- | --- |
| `two-checkouts` without its Nx case | 6 pass |
| `📤️arguments/🧪️tests/🟦️.ts` | 20 pass |
| `direct-owner.test.ts` | 8 pass |
| `declared-dependencies.test.ts` without the walk over the real tree | 4 pass |

The Nx case of `two-checkouts` did not run: Nx refuses to load outside its own storage. It does not use a changed path rule.

Rust: `rustfmt` parses `native.rs`, `direct_engine.rs`, `direct-owner.rs`. Nothing compiled. To run in the next round: `semio-framework-repo-graph-native-stage`, `semio-framework-repo-graph-producer`, `semio-framework-repo-cli --lib`.
