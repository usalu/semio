# Windows Qualification for 279a1210177f

## Frozen source

The sealed row bytes hash to `279a1210177f1b396c0adae8c4a8663ade7c9d1d112245baf99be6f039159ce3`, matching the snapshot descriptor and the activated macOS generation’s release source receipt. The cut has 173,721 files, 316 links and 1,797,675,977 source bytes. Its Cargo.lock and the ticket’s Cargo.lock both hash to `40f834c11a3957f08181c2f2643981b0e902e7285fbd87c277973aafbd09afc9`. The admitted Windows target is `x86_64-pc-windows-gnullvm`, built with nightly-2026-07-20 Rust, the pinned LLVM-MinGW 20261202 distribution, Clang 23.1.7 and the static CRT flag. The qualification build uses the dev profile with debug info disabled.

## SQLite link recovery

The first normal gate granted 2,560 MiB and one job. All Rust compilation reached the final executable link, which returned exit 101 with undefined `sqlite3_changes64`, `sqlite3_get_autocommit` and other SQLite symbols. The sealed target’s C compiler had produced the SQLite AMD64 object, but the build did not select a target archiver. Its 96-byte `libsqlite3.a` had no members, and the compiled Rust wrapper contained no SQLite implementation object.

An independent C probe linked against that exact failed archive and reproduced the undefined symbols. Using pinned `llvm-ar` on the same compiled object (SHA-256 `9cf5198d1cd5011998787eb547bb31428e786e35d0911d4584121ad6b8460c8f`) produced a 3,484,782-byte archive with one AMD64 COFF object. The same probe then linked successfully with the pinned Clang. The corrected build sets `AR_x86_64_pc_windows_gnullvm` explicitly and reuses the same immutable manifest, private lock and target directory. [First Cargo log](🗑️generated/w279-integrated.log) · [Archive probe receipt](🗑️generated/w279-ar-proof/receipt.json)

## Linked artifact

The corrected build completed through the normal 2,560 MiB, one-job reservation with Cargo exit 0. Cargo reported the new executable from the held cut’s CLI manifest in the dev profile with debug info disabled. The resulting 3,484,782-byte archive contained one AMD64 SQLite object and defined `sqlite3_changes64`. The admitted Cargo build completed in 27.11 seconds. The output was copied to a read-only ticket artifact and independently hashed.

| Property | Result |
| --- | --- |
| File type | AMD64 Windows PE32+ console executable |
| Entry RVA | `0x1250` in an executable section at `mainCRTStartup` |
| File size | 109,453,824 bytes |
| SHA-256 | `3390f242df70414acb39c028f03fc46b5e47e413b9644bbaebebc3c5abf5c332` |
| Imports | 292 named imports across 20 Windows system or UCRT libraries |

The independent Python PE decoder and LLVM agreed on the machine, entry and complete import table. The image contains native test-file dispatch, the dashboard launcher and the expected Win32 process and ConPTY imports. The external CRT import check passed. [Frozen executable](🗑️generated/w279/repo.exe) · [Qualification receipt](🗑️generated/routes/279a1210177f-windows-pe.json) · [Verifier](verify-dashboard-windows-pe.py)

## Optimized follow-up

A separate admitted 3,072 MiB qualification of the same freeze and Cargo.lock completed the full release profile. The 47,608,832-byte PE hashes to `55915f7fbb28908cece9722dd9e24eefd168ff404d14b2aa3f4bdd7313e76536`, which also matches the independent PE decoder receipt. It has the same AMD64 console type, entry at `0x1250` and 292 named imports from 20 admitted system libraries. The signed Windows scheduler and peer check still returned no eligible worker after the optimized link. [Optimized subject](🗑️generated/routes/279a1210177f-windows-subject.json) · [Optimized PE receipt](🗑️generated/routes/279a1210177f-windows-optimized-pe.json) · [Signed runtime readiness](🗑️generated/routes/w279-windows-readiness-optimized.jsonl)

## Reusable tool selection

Both ticket cross-build entry points select Clang, `llvm-ar` and the Cargo linker together from the existing checksum-pinned LLVM-MinGW bundle. Before Cargo, they compile a small native witness to Windows AMD64 COFF, archive it with the same pair and verify the actual member and machine type. They bind both target-specific environment spellings so a host archiver cannot shadow the selected one. Ordinary native Windows and non-GNU-LLVM builds continue to select their existing toolchain.

The independent LLVM fixture accepted an actual AMD64 archive and refused both a genuinely empty archive and an actual ARM64 archive. The ordinary ticket Cargo entry passed the GNU-LLVM target `--help` check with no manual compiler or archiver environment and no additional build. [Shared tool selector](windows_cross_tools.py) · [Neutral archive cases](windows-cross-archive-cases.json) · [Fixture driver](verify-windows-cross-tools.py)

## Enrolled Windows execution

The current signed readiness command used the live checkout’s enrolled submit signer and the fleet-published endpoint. Signed gRPC capabilities succeeded and advertised execution. The authoritative checkout peer gate found zero eligible Windows workers, and the remote execution scheduler listed zero Windows workers. The fleet inventory had one Windows origin, `g1-m05`, offline in dependency provisioning stage 3 of 5 after 201 attempts. The worker heartbeat was about 85 minutes old in the contemporaneous public inventory. Local inspection found no existing Windows runtime or available VM tool for this artifact. No Windows task was submitted. [Signed readiness receipt](🗑️generated/routes/w279-windows-readiness.jsonl)

A follow-up reported a fresh heartbeat for `g1-m05`, with liveness changing to `silent`. Provisioning remained at stage 3 of 5 with 201 attempts. The signed checkout gate and the scheduler continued to report zero eligible Windows workers. [Signed follow-up receipt](🗑️generated/routes/w279-windows-readiness-repeat.jsonl)

The post-link signed check again found no eligible Windows worker. [Post-link signed readiness](🗑️generated/routes/w279-windows-readiness-linked.jsonl)

## Optimized Windows release

The complete AMD64 console executable built in the release profile from the same frozen source and lock as the installed macOS release and the Linux guest. Cargo finished in 27 minutes 13 seconds. The host memory warden suspended and resumed the build during that interval. Both PE readers verified the 47,608,832-byte artifact with SHA-256 `55915f7fbb28908cece9722dd9e24eefd168ff404d14b2aa3f4bdd7313e76536`. LLVM independently matched the entry at RVA `0x1250`, 292 named imports from 20 libraries, native test-file dispatch and the dashboard process and ConPTY symbols. The signed checkout and scheduler probes still returned zero eligible Windows workers. These are compile and binary-format results. Runtime acceptance on Windows remains open. [Frozen optimized Windows executable](🗑️generated/windows-release/279a1210177f/55915f7fbb28908c/repo.exe) · [Frozen source and artifact receipt](🗑️generated/routes/279a1210177f-windows-subject.json) · [Independent inspection](🗑️generated/routes/279a1210177f-windows-optimized-pe.json)
