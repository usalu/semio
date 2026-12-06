# Compiler Wrapper Broker-Loss Custody

The previous standalone Rust scheduler stopped reading after admission and ignored failed RSS writes. A physical regression on the previous binary showed pinned rustc and its owned child still alive eight seconds after the admission connection closed.

The scheduler now uses the existing admitted process-tree owner. POSIX keeps the process-group leader unreaped with `waitid(WNOWAIT)` until the owned group settles, then collects the compiler's `wait4` usage. Windows enrolls the compiler in the existing Job Object before any compiler code can run and waits for enrolled processes to finish. Unix observes socket EOF after the verdict. The Windows sampler probes the admitted named pipe only after the synchronous verdict reader finishes. Scope cancellation retains shell exit 130 for SIGINT and 143 for SIGTERM. While the broker is present, the wrapper sends Done after physical settlement, usage collection, and stderr drain.

The exact optimized standalone Cargo wrapper has SHA-256 `a4992ed92605570c718fe1c99784a85a50024cc16a526fe6ffa9057df10090a2` and self-reported source digest `5aa4e91bb38babf9ab3dbb209be6e2aa715e9a0721da8ba21b8a8616a251ccd0`. The TypeScript receipt and an independent Python SHA-256 calculation agree over nine physical inputs. Actual Linux and Windows rustc dependency outputs together account for all seven compilation inputs. The other two inputs are the standalone manifest and lock. The production/fixture roster is `compiler-wrapper-custody-materials.txt`.

## Physical verification

| Environment | Result |
| --- | --- |
| Native macOS with the maintained TypeScript broker and optimized standalone wrapper | A normal pinned rustc compile returned zero, produced a runnable output and the broker recorded one Done with 85,196,800 peak bytes. The disconnect test held genuine rustc, Apple clang, and Apple ld on a private FIFO. Closing the broker returned exit 1 in 89 ms, with all three gone, no charge running, and no completion record on the disconnected broker. |
| Native macOS with independent Unix broker harness | The previous wrapper left the pinned compiler and descendant running. The fixed wrapper retired both in 0.42 s when disconnected. Separate signal cases returned 130 and 143, preserved the connection for Done and retired both processes. |
| Isolated Linux 6.18.60 ARM64 kernel | The static wrapper and physically separate compiler/linker stand-ins used the real Unix broker protocol. Closing the connection settled both processes and returned exit 1 in 95 ms. |
| Windows x64 gnullvm | The final standalone Job Object and named-pipe implementation linked as PE. The protocol and real process termination remain unverified on a Windows kernel. |

All 23 Rust companion tests and 13 scheduler receipt tests passed. The Linux and Windows link receipts are in `🗑️generated/routes/compiler-wrapper-custody-final-cross.log`, the Cargo/physical-broker receipt is `compiler-wrapper-custody-cargo-production-broker.log`, the Linux kernel receipt is `compiler-wrapper-custody-linux-guest.json`, and the dep-info reconciliation is `compiler-wrapper-custody-source-closure.json` in the same directory.

The Windows pipe observation uses the Win32 peek operation on the existing authenticated connection. The writer and sampler share a serialized handle, and no blocking verdict read remains once RSS reporting begins. [Win32 named-pipe documentation](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-peeknamedpipe)
