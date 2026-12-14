# Coordinator File Comparison

At approximately 10:21 UTC, a read-only scan took the g1-m06 snapshot `1797046781608-000000-g1-server`, then inspected 23 available post-cursor segments for the four exact paths below and selected the greatest observed HLC. A follow-up check found no missing numbered segments between each snapshot cursor and observed per-origin head. This is a bounded observational LWW comparison, not a locked official full fold: heads and records may move while read and retirement/other protocol semantics were not independently replayed. Each cited store blob was present and independently SHA-256 verified.

| Path | Observed store SHA-256 | Local SHA-256 | Result |
| --- | --- | --- | --- |
| PDF 1.7 page windows `✏️s/.../🖼️page/🪟️windows/🦀️.rs` | `767a8fe5a2c841516f0340b6c00a5cee026adc28ff39fd259ae06bdf62da2029` | same | Equal |
| Framework `🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` | `083857beb2b176383ef947bba24b19ebdbe0da907a784f5d58576f9e3a11674a` | `a83154a4dbf35403695a146ccb054bfb734a69fc459dc1d725e072fd6403c4a0` | Different; latest observed event `1797049995516-000000-g1-server` |
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts` | `567b7b72c10e26059a9a32b9212f084a9ac0eb6622c123b471c08a048b1f39e3` | `1709391c23c510037f30b404f4f4855f6754c567e97b5cb800779a9fca05f9b5` | Different |
| PDF root `.../📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml` | `d595503abcf5456193d7e7692986700a21eadac7187881f04648ba73bf0860dc` | `a524ad62f59d5c61fe4d81b5ff0b13a9d9afa082034a19cdb310074539c17686` | Different |

Stdio has the previously inspected one-line local compare-only physical read. The PDF root Cargo diff is the locally authored three-entry factory-shards roster. Both are textually small, but safe reconciliation still depends on their related source, tests, and current owner intent. Reserved-routes has substantial independent changes: the store version handles interaction inline while local uses the reserved commit path and fault-page handling. It is not safe to replace either wholesale. This inspection applied no writes to the replica or source and did not alter retirement.
