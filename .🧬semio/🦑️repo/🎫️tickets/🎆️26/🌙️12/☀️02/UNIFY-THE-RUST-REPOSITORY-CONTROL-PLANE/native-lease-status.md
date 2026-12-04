# Native repository lease status

## Command ownership

The public Rust entrypoint owns lease-status argument selection, physical registry and arrival-queue reads, session attribution and process identity checks, standings and ETA, wait-for edges and cycles, the violation tail, and English and German rendering. It reads shared policy and message declarations and checks the live policy before using the embedded Rust reader. The original implementation still accepts custom order policies and option spellings outside the native gate. The observer never prunes or modifies lease registry records.

Machine admission remains a call to the existing host capacity sampler and evaluator. Rust requests only that section from a private admitted helper and runs the helper in parallel with the physical lease observation. The helper uses the ordinary build launcher and stops before dispatching another status command. Its separate 10-second deadline and bounded output protect the parent. A cancelled call exits 130 and stdout stays empty. An unavailable machine sample reported by the host authority keeps the existing optional admission semantics. An unresponsive helper produces progress and a failure on stderr instead of a partial report. Rust terminates the owned helper process group on interruption or timeout.

The physical reader bounds open file content, tail bytes, directory rows, graph connections and total report size. A single history read supplies ETA inputs for every holder in its directory. The explicit `--violations=0` filter now suppresses violations in both implementations. The TypeScript slice previously treated zero as the unbounded final slice.

## Verification

A language-neutral fixture populated the real on-disk registry and arrival queues. Rust and the independent TypeScript implementation gave the same reports and exact text in both languages for holder standings, ETA, yield request, machine admission, wait graph and cycle victim, and three recent-violation filters. Ajv validated the reports. The separate public process test exercised an explicit directory, all known directories, the admission section, German output and clean JSON stdout. Seven focused corpus tests passed. The final CLI cross-checked for Windows GNU. Windows process execution remains unverified.

The optimized public command observed seven live holders, four machine grants and four machine waiters in one indexed checkout sample. The live `--all` query reported 12 directories and 33 holders, with admission attached to the first directory. Seven interleaved macOS samples gave an 81.3 ms median for the parallel native route and 67.3 ms for the TypeScript route. The initial sequential native route had a 158.7 ms median in a separate run. The native route's extra process boundary remains measurable. The capacity evaluator and its OS sampler still run in the managed TypeScript helper.

Suspending an owned helper in an independent macOS process test established both bounds. Sending SIGINT returned 130 with empty stdout and no surviving child. Leaving the helper suspended produced the expected stderr progress and timeout at 10.01 seconds, exit 1, empty stdout, and no surviving direct child.
