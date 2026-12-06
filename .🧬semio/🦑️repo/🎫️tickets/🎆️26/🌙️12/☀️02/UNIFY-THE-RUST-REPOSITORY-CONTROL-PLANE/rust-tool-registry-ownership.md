# Rust tool registry and package selection

The CLI now imports the same Rust registry crate during construction and execution. The registry owns inventory validation, and its pin reader receives a workspace-bound file-reading function. This preserves the CLI's bounded file checks while allowing the framework to test pin selection without initializing a repository CLI.

The locked release source audit used Cargo.lock SHA-256 f2dbdd15f2fa1e1802b734000486383ebdabd2bad1ebbc293fa85d77a105d96b for each target. At that revision all audited units met their source limits and had their required generated inputs. The audit measured release source composition. The table describes the CLI library.

| Target | Audited units | Files | Active lines | Limit |
| --- | ---: | ---: | ---: | ---: |
| macOS ARM64 | 405 | 185 | 18,236 | 18,500 |
| Linux ARM64 musl | 405 | 185 | 18,194 | 18,500 |
| Windows AMD64 MSVC | 404 | 187 | 18,416 | 18,500 |

The earlier frozen public binary c68e3e9b1bf5 passed 36 inventory comparisons, 14 Cargo pin cases and six cold Python/Go cases. The source audit and those public runtime checks identify different points in the shared tree.

## Package selection

A subsequent test supplied two possible package locations and showed the TypeScript resolver enumerated the wildcard store even when the first explicitly declared package was present. A wildcard with multiple installed package versions could also select different scripts depending on filesystem enumeration order.

The Rust framework and TypeScript resolver now visit package roots in declaration order, expand a wildcard only when reached, and order names by UTF-8 bytes. The neutral fixture includes ASCII, a full-width character and a supplementary Unicode character. The Rust process test inserts the directories after iteration has started. SQLite independently reproduces the expected order. The locked Rust framework suite passed all four tests, including a real filesystem wildcard traversal, and the TypeScript resolver passed all 38 suite cases. A brittle admission test now exercises the actual run entry point and observes the operation sent to admission. Frozen public CLI 761266ee62f50233bc4e7e63eae6bfaa14bdc712cce731b226bd170ca68a2628 passed five checkout setups with seven invocations each. Both wildcard directories contained the same executable in the competing-installation case, and the public resolver chose the first by canonical name. The other cases covered the direct first hit, a single wildcard hit, a missing script, and a missing interpreter.


## Alias pin selection

A live pin source that changes on every read demonstrated that resolving a declared alias read the same primary pin twice. The alias returned the second value even though a direct lookup returned the first. The Rust and TypeScript resolvers now resolve the declared primary once and append the alias prefix to the selected command. They continue to resolve a genuine sibling executable by its own name. The new test failed before the change with two reads, then passed with one. All 39 TypeScript resolver tests passed, including the independent Lodash alias vectors and SQLite ordering oracle.


## Shared execution authority

Long-running callers now borrow a single immutable parsed copy of the authored execution policy. Each call still reads the active workspace's bounded registry file. A change to executable ownership, allowed callers, admission rules or invocations invalidates that execution policy. A workspace may localize a tool description. Display uses the live description, and execution continues to use the authored declaration.

The neutral 14-case authority fixture and its Rust test now live beside the shared registry. The five-test framework suite passes independently of the CLI. A Python/SQLite implementation agreed on all 14 cases, including duplicate object keys, reordered policies and incompatible translations. A separate CLI integration test changed, removed and restored the live file within one process. It verified a fresh authorization check at each step and reuse of the original policy object after restoration.

Frozen macOS CLI 1234defe4a05122ae63f37400b4a740c2a1a175cbdd6eb5d26fa31fdd44d1d92 passed six public inventory checks over original, translated and restored workspace files in English and German. Four bilingual execution checks also verified primary and alias arguments against an independent executable. The preceding single-pass alias revision faa06de79864 passed the same four invocation checks.

In an isolated warm-process benchmark, three batches of 64 exact-document checks gave median times per access of about 3.02 ms for repeated decoding and 0.018 ms for shared lookup. Both branches compared separately allocated live bytes. The measurement excludes filesystem reads and process startup, and used debug-profile dependencies on a loaded host. It measures reusable policy lookup only.
