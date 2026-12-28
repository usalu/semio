# Graph admission file-edge diagnostics

The owner admission walk retains the workspace-relative file that first admits an owner by a file edge. The trace schema declares at most eight heavy owners and five unique sorted paths per owner; path samples exclude absolute, backslash, empty, dot and parent components. Selection, task and dependency counts and admission order are unchanged. The budget refusal carries these samples into the existing bilingual via rendering. The samples are bounded and do not guarantee that any specifically requested owner appears.

The language-neutral fixture exercises a duplicate owner, selection/task/file distinction, seven candidate first edges, bounded ordering, unsafe path exclusion and refusal rendering through the real walk. SQLite independently selects the sorted distinct first paths. The schema assertion demonstrated red before implementation in run 20261227T011519337Z-29581-8yr6ec. The final focused and existing budget suites passed in run 20261227T011728687Z-44966-5mffbx: 19 tests, 111 assertions. A path-limited git status in run 20261227T011740116Z-46593-ubqkcd reported precisely the three edited sources and two new fixture files; the shared worktree was not mutated by git.

Rust pinned-plan and public-catalogue consumers parse the admission schema as serde_json::Value and read only the unchanged execOwnerSelection definition. Pinned-input readers also compare the entire schema bytes against the binary-embedded copy; therefore an older binary correctly fails that freshness check until its normal promotion. This is source inspection, not a Rust rebuild or proof of active generation adoption. No build, promotion, restart, or release acceptance was performed.

Authored files:
- build/🧬️schema/🚪️admission.json
- build/🕸️graph/🚪️admission/🟦️.ts
- build/🕸️graph/🚪️admission/💰️budget/🟦️.ts
- build/🕸️graph/🚪️admission/💰️budget/🧪️tests/trace.json
- build/🕸️graph/🚪️admission/💰️budget/🧪️tests/trace.test.ts
