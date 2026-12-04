# Native lightweight tool execution

`repo tools exec --light` now resolves and executes eligible programs from the Rust entry. It uses the authored tool registry, installed runtime, managed package namespace, executable aliases, argument prefixes and suffixes, and the registry's environment filters. Tool arguments after `--` retain their order and content. The native run record owns the merged artifact log and the original exit status while the live stdout and stderr streams stay separate.

The native route uses the warm installer receipt and checks the live registry against the embedded registry before using its admission policy. Commands that require admission or applied compiler custody, bare Bun test commands, cold namespaces, changed registry policy and invocations using the explicit process termination ledger use the existing command route. Direct Unix execution owns a process session and applies the shared graceful termination policy. The Windows branch uses an owned Job Object and handles console cancellation.

## Verification

- The full native CLI library suite passed 36 tests, including filtering, command admission and run-record settlement with nonzero status and both output streams.
- The standalone executable and retained Go build entry produced identical Node results for binary stdin, opaque UTF-8 and empty arguments, explicit working directory, localized and filtered environment, and separate stdout and stderr. Python subprocess and direct Node execution supplied an independent comparison.
- Python subprocess tests confirmed the C compiler's version and preprocessing output against direct compiler launches. The OS process view identified the Rust frontend while Node and the C compiler were running. Pseudoterminal input and shell signal status also matched, including cancellation escalation for a child ignoring `SIGTERM`.
- Cargo cross-checks passed for `x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`. The process comparisons ran natively on macOS.
- Seven alternating Node probe runs on the same macOS host had median elapsed times of 233.0 ms through Go and Bun and 36.0 ms through Rust, including the Node process in both cases.

The reusable process comparison is `verify-tools-exec.py` in this ticket.

The Rust gate runs registered direct Bun scripts and Bun builds through the managed workspace. The three-way verification compared real Bun, the Go and Bun route, and standalone Rust for argument boundaries, working directory, output, exit and artifact bytes. See [Bun tool verification](verify-bun-tool.py).

## December 4 — Bun evaluation arguments

The production installer probes registered Bun using an evaluation string followed by a fresh challenge. The old native classifier accepted an evaluation only when there were exactly two arguments, so it deferred this probe to the build runtime. The focused native command returned its unhandled status 75 on the real challenge before the fix. The Rust classifier now accepts positional evaluation/print arguments, including an explicit switch delimiter. An option before that delimiter remains with its existing owner.

Five real commands were compared using the managed Bun executable, the recovery gate and freshly compiled native warm preparation. Exit codes and both output streams matched. Cases include the installation challenge, spaces, an empty argument, Unicode, print, and a literal option after the delimiter. A preload option before the delimiter still declined native handling. The focused test covers warm resolution and process launch. Fresh full release activation remains pending. [Three-way process check](verify-bun-eval-argv.py)
