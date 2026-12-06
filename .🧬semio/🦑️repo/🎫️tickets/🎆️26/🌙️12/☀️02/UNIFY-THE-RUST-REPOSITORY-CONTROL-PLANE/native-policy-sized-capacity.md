# Native policy-sized capacity execution

The registered capacity command continues through the normal scheduler single-flight and disk checks. For an issued native ledger, an operation and preferred job count reach the Rust scheduler and child owner without requiring an explicit memory claim. The Rust owner uses validated policy, the fresh measured host, and the locked queue and grant roster to select the actual jobs, CPUs, and reserved memory. The physical grant stays nonretained for its entire life and is retired by its owner after process settlement.

The nominal tool plan keeps fixed memory separate from variable memory, matching the retained TypeScript plan. The child independently checks the actual booking and the nominal fields. This matters when a policy admits a smaller fixed booking or reduces the requested jobs. Fixed operations preserve the invocation’s parallelism environment. Job-based operations receive the actual admitted parallelism. A nested explicit claim cannot treat a policy-sized grant as a retained reservation.

## Independent qualification

The predecessor CLI completed both retained language controls but refused the native policy request before launch. The successor with SHA-256 42f9919f5059744bbf858119ecfbf25fc3cff92c0548b883c6fd4514b4bcba98 passed six registered public cases on macOS:

- English and German against both native and retained ledgers matched the 512 MiB fixed booking, one job, one CPU, zero variable memory, literal arguments including Unicode and an empty element, working directory, output, and exit 7.
- Native public run-many asked for two jobs. The actual host sample selected one job and one CPU. The physical booking was 3,584 MiB, comprising 1,536 MiB fixed and 2,048 MiB variable. The child received parallelism 1 and exited 7.
- SIGINT during a native nonretained child returned 130, reaped the child, and left both the grants and queue empty.

The neutral fixture was validated with Ajv and reproduced independently by the retained TypeScript scheduler, covering a fixed query, seven-of-eight task slots, and a 2,964 MiB booking below its 3,072 MiB nominal fixed value. The private physical Rust fixture also checked real process ancestry, refusal to borrow a nonretained grant, and retirement after exit 7.

Exact locked ARM64 Linux musl and AMD64 Windows GNU test-source builds passed. Native execution receipts are from macOS. The focused macOS launch suite also showed that an independently forged nominal value, a retained bit, or an undersized observed booking cannot start the process.

The affected source files and SHA witnesses are tracked by the ticket’s materials list and generated receipt. The public verifier uses a private native ledger initializer and independently checks the recorded binary and initializer digests before and after.
