# Rust CLI startup and release qualification

Root help and unknown-command selection previously loaded the 57,606-byte localized help index to look up flags or languages. The CLI build script now derives flag ownership, alias precedence, and supported language and backend values directly from the authored catalogue. Production root-help selection uses the compiled Rust lookup. Detailed operation help still loads its presentation data on demand. The separately linked ARM64 compiler check covered the whole CLI library and test runner. Wall-clock startup on this revision awaits a linked release.

The independent SQLite reference ranked authored flags by value requirement and declaration order. The native Rust probe agreed on all 152 spellings from 148 authored rows and rejected the unknown spelling. The initial generator exceeded the CLI line allowance. Grouping its match arms by the four combinations of flag scope and value requirement preserved every lookup. The production limits stayed intact.

| Platform | Audited build units | CLI active lines | Limit |
| --- | ---: | ---: | ---: |
| macos | 407 | 18415 | 18500 |
| linux | 407 | 18373 | 18500 |
| windows | 406 | 18451 | 18500 |

The macOS producer for the earlier sealed source 3295c7fcadc4 has acquired the shared Rust image and is compiling. Its acceptance watcher covers startup in both languages. Successors containing the language-only help fixture must additionally serve every fixture from the fast Rust path. Linux and Windows have independent build requests. The signed g1-m06 fleet run also verified cancelling a running action and reattaching to its terminal result. A separate public Help test reached its worker and exposed a CLI test target with 262 source files against its allowance of 256. The test target repair is being handled independently from production source qualification.

[Compiled Rust and SQLite comparison](🗑️generated/routes/compiled-help-dispatch.log) · [Linux compiler evidence](🗑️generated/routes/live-compiled-help-linux.log) · [Signed fleet execution and cancellation](fleet-owner-recovery-and-enrolled-execution.md)
