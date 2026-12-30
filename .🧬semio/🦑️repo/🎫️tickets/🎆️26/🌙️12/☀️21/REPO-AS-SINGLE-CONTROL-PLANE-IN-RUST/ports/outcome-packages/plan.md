# Order and conditions (agreed with the coordinator, 23 Dec)

P0 goes in directly after turn 8. P9 to P15 go in together after turn 20: one step, one build. `P14-gate` follows with a rebuilt Windows program.

Conditions for the step:
1. One patch per package, applied in a fixed order by one script with `check` and `apply --apply`, so that a fault can be traced to its package.
2. The law list is empty at the end except for agreed exceptions, each with its reason beside it, and the law fails the build on a new finding.
3. Tested on a copy with everything before it in place; until turns 8 to 20 are live, tested on the replay, with a note on what may still move.
4. One sentence of proof per package that no text a program reads was translated.

Own checks: JOBS=2, beside other builds, only above 14.5 GiB free disk and 25 % free memory.

## Condition 2: how the law ends

Last patch of the step (`law.patch`, after P15): `📋️remaining.json` and `--shrink` go away. In their place stands a closed list of exceptions, each with its kind, file, count and a reason in English and German. The Rust test and the Python oracle fail on any finding that is not listed, on any exception whose place is gone, and on an exception without a reason.

Exceptions expected on 23 Dec:
- `🚀️launcher/📥️install`: built by plain `rustc` without crates, prints both languages itself.
- `🚦️rustc-gate`: until `P14-gate` goes in with the rebuilt Windows program.
- 27 places in the replica and attest crates: converted by sync-ready.
- The four entry-point exits and the unbuilt doctor files should be gone by then (turns 8 and 20).

Limit of the law: it sees print macros, `return Err(...)` patterns and exit numbers line by line. A sentence that travels as a `String` through several functions is not seen; those were found by reading.
