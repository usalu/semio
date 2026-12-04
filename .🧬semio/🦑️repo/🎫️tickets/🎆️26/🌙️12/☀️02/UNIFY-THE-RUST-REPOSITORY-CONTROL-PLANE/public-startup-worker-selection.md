# Public startup and private worker discovery

Public invocations previously entered the typecheck compiler, local typecheck, Go test reader, unit planning, capacity and fleet worker selectors before ordinary command dispatch. Several of these selectors read and parse their embedded JSON policies, including on an ordinary version request. The launcher now checks the first operating-system argument before entering private worker discovery. Public command names, common public options and an empty argument vector skip that work. Future private options continue into the existing worker dispatcher. Installation selection still happens first. Private workers still receive the original OS argument bytes.

The maintained Rust test checked 13 language-neutral cases. The ticket verifier checked the same cases independently using SQLite, then alternated 12 complete process launches on each of two immutable debug binaries for each command. The first pair warmed the files. Both executables returned identical stdout and successful exit status in all 96 launches. A real fleet reader received an option-shaped filename on stdin and returned that exact filename and worker identity.

| Measured macOS ARM64 command | Previous median, ms | Changed median, ms |
| --- | ---: | ---: |
| Public version | 8.22 | 7.28 |
| Public build route inventory | 6.06 | 5.58 |
| German build route inventory | 6.55 | 6.13 |
| Private fleet argument reader | 6.45 | 6.48 |

The previous executable was 80ed977a669f and the changed executable was c692324d2921. These measurements describe this host and these debug binaries. An installed optimized build needs a separate comparison. Exact locked source checks passed for all 377 first-party units on each of macOS ARM64, Linux ARM64 musl and Windows x64 MSVC. These checks cover source admission. Public commands executed on macOS. [Independent verifier](verify-private-worker-dispatch.py)
