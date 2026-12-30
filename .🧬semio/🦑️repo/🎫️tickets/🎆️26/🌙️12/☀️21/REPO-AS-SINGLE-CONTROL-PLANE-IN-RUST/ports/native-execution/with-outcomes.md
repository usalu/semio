# 🤝️ My patches together with the outcome packages

State 23 Dec 2026, afternoon. Checked on copies of the touched files only; nothing compiled.

My first seven patches (`cacheable-outputs`, 7d, 12, 13, 14, 16, 17) and the waiting turns with P0, P9 to P15 and the law share files. Four of them cannot take both sides as they are:

| File in the build library | Theirs | What the common version does |
| --- | --- | --- |
| `📤️arguments/🟨️.mjs` | P13 | keeps the path rules of 12 and the coded errors of P13 |
| `🕸️graph/🏭️native-producer/targets.rs` | P14 | `replay_admitted` returns a `Fault`, `graph.target-not-object` |
| `🕸️graph/🧱️native-stage/native.rs` | P14b | the check of 12 for a script outside the workspace returns `graph.command-source-outside` |
| `🕸️graph/🕰️generations/🧬️schema/🗜️runtime/🔣️.json` | P14b | generated again from both sources |

**Decided 23 Dec: the packages go first.** The order is now `with-outcomes/after-packages.patch` (one patch in place of my first seven), 15, 9b, 9c, 10. 9c and 10 are cut again on turn 10; 9b and 15 are unchanged. At 11:59 all five applied to the live files without a shifted line.

Checked at 11:57 on an old tree copy with this state laid over it (macOS):

- Outcome law: no finding in a file of mine, also with 15, 9b, 9c and 10. The check for unused sentences was left out there, because the files of turn 20 were missing; it has to run again on the fresh copy.
- TypeScript, with all five patches: arguments 20, contracts 4, runtime schema 3, target policy 11, operations 23 + 3 + 2 + 26, recovery 12, dependency capacity 27; none fails.

Not checked: compiling and every Rust test (round 18). 8b and 9 were only compared by file name: 8b shares `🔌️mcp/🏃️process/🦀️.rs` with turn 10, 9 one `Cargo.toml` with turn 15.

Fault found on live, repaired there at 11:59: P13 brought the converted source of the compiler gate, its text file waits in P14-gate, so the gate does not compile. `with-outcomes/gate-source-back.patch` put the one file back.

**12:10, fresh copy of live with the packages:** the outcome law passes in full with my patch. TypeScript: recovery 12, dependency capacity 27, arguments 20 + 4, runtime schema 3, target policy 11, comparison script 26 cases, all pass. Invocation plan 20 of 22 with `18-plan-refusal-exit.patch` (a refused plan ends with 3 since the outcome packages; the test data still said 1). The other two fail without my patches too: a lease path over 256 characters, because of the place of the copy, and the check of the Cargo manifest, which finds no Cargo in the empty environment of the test and has no stored answer in a fresh checkout.

Hand-over for `apply-verified.py`: `🗑️generated/after-packages/order.txt` and `table.json` (61 files, 7 new, 4 deleted). Rust sources no workspace build sees: `outside-the-workspace.md`.

Round 18 builds `repo-cli-command-tree`, the four graph crates and `repo-cli`; `crates-of-patch.py` shows that these compile every Rust file of the patch. It fails when one of the five named programs of `repo-cli` or the command tree test did not run.

Do it again after a change of live: `merge-with-outcomes.py <repository> <new folder>`, `resolve-with-outcomes.py <folder>/merged`, run `🧬️schema/🗜️runtime/🟦️.ts` of the generations there, `cut-with-outcomes.py <folder>`, `cut-late.py`. These need the state of live before the packages. `order-with-outcomes.py` lists the conflicts of all patches.
