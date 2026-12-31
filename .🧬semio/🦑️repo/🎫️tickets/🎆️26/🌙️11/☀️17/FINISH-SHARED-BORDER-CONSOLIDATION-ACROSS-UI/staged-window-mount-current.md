# Staged actions follow the source window mount

A staged form now subscribes to window mount changes alongside document revision changes. Its window token stays current while the same pane is mounted. Closing that pane cancels the form query and prevents late controls from appearing in a replacement pane with the same ID. If the stage is already executing, it signals cancellation and waits for that continuation to settle before releasing its lease.

## Verification

- Before the fix, the real browser input funnel left the form pending after its pane was replaced. The regression checks that the original query is aborted, the draft settles as refused, and late controls never publish.
- The execution test reproduced a missing cancellation signal after the source pane was retired during a staged commit. It now verifies the original operation aborts and its lease closes after settlement.
- Twelve browser suites passed 158 tests. Seven changed TypeScript sources passed the project-config semantic checks. SQLite independently verified the portable mount event fixture.

## Sources

- [Portable staged-window fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/staged-window-mount.json)
- [Staged execution tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📝️staging/execution.test.ts)
- [SQLite oracle](verify-command-admission.py)
