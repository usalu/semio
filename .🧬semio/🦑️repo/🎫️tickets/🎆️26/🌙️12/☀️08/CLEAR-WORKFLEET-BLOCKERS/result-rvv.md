# result-rvv (12/12 08:06)

## Done
- Classified all 135 REV restores. No generator exists for the norm schema leaves: `🔗️.graphql`, `🛰️.proto`, `🟦️.ts`, `🔣️.json` under `🧬️schema/{📸️snapshot,🔺️diff,🧬️mutations}` are hand-authored facet mirrors of the Rust leaf (see law `📚️library/⚖️laws/🧩️plugin-consistency/🧬️schema-overhaul-s2/🪞️facet-mirror-drift`: "F-wave agents rewrite each artifact's facets"). Mutation fixtures (`🔣️.diff.json`), sqlite/binary/text snapshot leaves and `.feature` files likewise have no codegen target (searched project manifests, framework rust/ts for writers). So `repo run <project>:<target>` had nothing to run; I did not invent one.
- Replaced the generator oracle by cross-checks per file: (a) B-only identifiers referenced by other files, (b) B-only definitions/lines already defined elsewhere (= moved, A deliberate), (c) A-only tokens (zero for all 135: B is a strict superset everywhere), (d) include_str!/#[path]/relative-import/Cargo path targets exist, (e) lane evidence in coordination/result/brief files, (f) mtime after 06:35.
- en1993 graphql/snapshot/diff and io snapshots: B correct. The model itself (`schema/🦀️.rs`, `snapshot/🦀️.rs`) uses `semio_s_plugin_norm_compliance::design_case::{CaseNumber, CaseRow, CaseText}`, so `cases: [CaseRow!]!` belongs in the mirrors; TS2's split only reorganised mutation leaves (insert-case etc. into general-cases). Same for en1993 edit-rules/table (case rules), sqlite `en1993_case*`.
- 2 reverted to A (see rvv-actions.md): vdi3805 inference unit tests (moved to published-record-corrections), hub Cargo.toml (xlsx members removed).
- Staffage `.feature` files: B is the oracle-tag format; 106/139 staffage features already use it, the 21 restored were the only regressions of an ongoing upgrade; kept B.
- din18599 pvMonthly/thermalBridgeCorrection/fanSchedule fixtures, iso16757 type5 evidence, en1997 baseInterface fixtures: B-only symbols present across other, untouched files (sibling fixtures such as change-zone-fan-schedule/noop); kept B.

## Verified-by
Static only: git blob diffs, ripgrep xref, path-existence scan, hash check before write (current == B). NOT compiled or tested.

## Not done / risks
- No compile/test of the 133 kept B files; REV's note stands. Suggested: `cargo check` of norm din18599/iso16757/en1993/vdi3805 crates once capacity is free.
- Lanes TS1-TS5/SP*/XSP do not mention norm paths in their results, so no lane-claim evidence beyond the two above; an owner who knows another deliberate A should re-apply and post a line.
