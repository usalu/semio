# 🕸️ Engine work package: state on 24 December

**Not verified yet.** The current sources have not been compiled or tested, and no benchmark has run. The coordinator's job `check-all.sh` runs `engine/test.sh locked`, which writes `🗑️generated/engine/test.log` and `bench.log`.

## Built

Crate `semio-s-trinity-port-graph-rewriting` (`✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🔨️modules/🕸️port-graph-rewriting`), registered in the rewriting `Cargo.toml`.

- Schema, language-neutral vectors, `README.md` as the definition of the semantics, networkx oracle.
- `PortGraph` with kind index, port incidence index and an id-independent hash, all updated per change; `apply` returns the inverse effect.
- Budgeted `MatchSearch` with a selectivity-ordered plan, canonical order and miss explanations.
- Budgeted `Rewrite` on a double buffer, so a step is atomic; cycle check with a bounded isomorphism test.
- Settled semantics of `semantics-decisions.md`, points 1 to 16.
- Changes to the interface are in `engine-interface.md`.

## Commands and results

| Command | Result |
|---|---|
| `uv run --no-project --with networkx==3.6.1 --with 'jsonschema>=4.26.0' python3 -I 🧪️tests/🔮️oracle/🐍️.py check` (in the crate folder) | 251 vectors, 0 mismatched |
| `sh engine/test.sh`, run of about 04:00 (`repo cargo test -p semio-s-trinity-port-graph-rewriting`) | compiled; index law test passed; 7 of 9 integration tests passed; 4 vector checks and 4 conformance checks failed |
| benchmark | never run |

The failures of that run had three causes, fixed in the sources afterwards and **not yet confirmed**:

1. An ignored write to a node field gave one warning per variable instead of one per assignment (conformance).
2. An ignored write also stopped an `ensure` group from ever being reused (`random-002`, `random-188`).
3. A cycle was only compared with the latest earlier graph of an equal hash (`triangles-are-not-the-ring`). It now compares with up to 8.

Before that, a partly written `strategy` or `limits` object filled the missing fields with `0` and `false`; this is fixed and was confirmed by the 04:00 run.

The one compiler warning seen (an unused field) is fixed. Warnings from framework crates are not from this package.

## Open

- **Second wave (`second-wave.md`) is mostly missing.** `any` and `free` ports are accepted and silently ignored. There is no `with_domain`, so `Domain` has no effect. Mode `all` still treats any shared element as overlap. `inadmissible` and `unknown-property` are never produced. Done: `times` with `completed`, forbidden conditions, port properties in expressions, `sin`, `cos`.
- The benchmark has only placeholder expectations: whether a frame budget of 2,000 units stays under 16 ms is unknown.
- Not budgeted per unit: a change to a node's content costs its degree.
- Explanations run an extra budgeted pass after a miss, which `engine-interface.md` now says.
- `Cargo.lock` of the rewriting workspace was brought up to date by `repo cargo`.
- Tool output to delete once read: `🗑️generated/engine/`.
