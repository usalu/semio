# Registered tool execution through the Rust capacity gate

The native public route now resolves the registered tool and its first matching literal argument prefix, builds the filtered child environment, books the repository’s physical grant and runs the actual process. The grant is held until the owned process settles. Unmarked stores still use the retained runtime during the single-writer transition. Positive runtime results below are from macOS ARM64 debug executables.

| Frozen executable | Public behavior verified |
| --- | --- |
| `217fa60d571f` | English and German Go queries, both SIGINT modes, descendant reaping, matching parent ownership, genuine sibling refusal despite a copied grant, plan and scheduler job. |
| `3a59ac2067c9` | Eight explicit formatter/query cases and four ordinary registrations with fixed default policies. Real Rust tool aliases and gofmt ran. Registered substitutes exercised Cargo, Go, uv, Bazel and Docker with harmless arguments. Default Cargo build kept its task-sized path. |
| `726d8ad54814` | Ten public Go cases confirmed the child output in the finished Run log, a single outer job on borrow, and exit 130 with a real network-blocked Go child. Eight adjacent debug comparisons measured median 92.0 ms native versus 399.9 ms retained on this host. Fourteen CLI tests cover independent stdout/stderr, early refusal and a detached process holding output handles. |
| `44871c44c336` | Seven bilingual light-mode cases covered Go, Cargo frozen metadata and uv. A registered admitted tool still obtains a grant in light mode. Non-frozen metadata and a compiling command remain on the Cargo-specific route. |

The Rust request now caps the fixed block using effective host memory, the policy floor, maximum share and declared per-operation minimum. Twelve neutral sizing cases agree with the retained TypeScript implementation and Ajv. The Rust request package passed all seven tests, including the whole fixture. An actual 2048 MiB declared host could not admit the retained 256 MiB Go request due to its separate managed capacity budget. Physical booking must be tested where that budget allows a child.

The registry now describes the operation once. Resolution of aliases, owner defaults, argument-prefix rules and rustup delegation happens before fixed versus task-shaped admission. Fifty-six language-neutral routing vectors passed a SQLite comparison. Public tests for ordinary inherited-mode tools, delegated rustup and the smaller-host booking are in flight. Structured capture and variable-sized compilation require their own process and reservation evidence.

[Go and cancellation evidence](native-admitted-tools-route.md) · [Default policy receipts](🗑️generated/routes/tools-fixed-rules-fixed-defaults-3a59ac2067c9-defaults.json) · [Light policy receipts](🗑️generated/routes/tools-fixed-rules-tools-light-44871c44c336-light.json) · [Go Run and latency evidence](🗑️generated/routes/native-admitted-go-public-final.log)

## Independent release work

The separate immutable `99f03212fd14` source produced an optimized static ARM64 Linux executable in 15m57s. Its SHA-256 is `9aec43a7c1d6877751465198681481913b27a9c0f3fe9cb761cc2c59831935f3`. The genuine Linux guest and both Ubuntu 24.04 devcontainer invocations passed. Their 16 markers cover the MCP boundary, stage, Go, cache, scheduler, fleet and graph. The capsule verifier independently matched 29 inputs. This release predates the direct admissions listed above. [Capsule custody](🗑️generated/routes/99f03212fd14-linux-capsule-verified.json)

The cache collector now recognizes a previous-boot backing volume through its live image-to-mount association. This restored its normal public dry run. Ten cases include genuine and wrong backing identity, capacity and mount claims. [Collector evidence and remaining baseline failures](rust-gc-cross-boot-public-proof.md)

## Inherited-mode and delegated tools

Executable `f637935990de` passed all 56 registry vectors and ten public gate qualification cases. The sixteen real public Node and Python cases passed across two languages and both stores. Ordinary calls booked a grant on the initialized native ledger and added no scheduler job. Explicit light calls ran without a grant. Real `rustup run nightly-2026-07-20 rustc --version` passed in both languages on both stores, in ordinary and light mode, with the delegated rustc query classification. [Node and Python](🗑️generated/routes/tools-inherit-tools-inherit-f637935990de.json) · [Rustup](🗑️generated/routes/tools-rustup-tools-inherit-f637935990de.json)

A 4096 MiB declared machine physically held and retired a 512 MiB Go query grant in both implementations. The larger command queued a 1280 MiB request in both. Capacity was unavailable for that larger child in this run. [Small-host public checks](🗑️generated/routes/tools-small-host-tools-inherit-f637935990de-native.json)

The admission gate, planner and estimator now reference one validated host-policy document. This removes a duplicate JSON parse and a duplicate in-memory policy tree. Eleven native capacity-admission tests passed, including actual child execution, wait/retire and nested ownership. The isolated latency impact has yet to be measured.
