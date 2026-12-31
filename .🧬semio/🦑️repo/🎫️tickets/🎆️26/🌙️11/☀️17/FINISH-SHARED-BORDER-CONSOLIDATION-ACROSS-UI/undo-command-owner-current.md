# Undo retains the addressed editor's history

The browser reads local undo availability and edit order from the same program instance used to look up remote history. The instance order map already records when each program accepted a history patch. The command now uses that map together with the target's history projection.

Previously, a submitting remote undo could be bypassed because a sibling had committed a later local edit. A second failure occurred when the sibling lacked local history and the addressed editor had a newer local edit. Both cases reproduced through the browser input funnel. They now choose the correct route.

## Verification

- All 30 cases in the focused browser input suite passed, including the two new history cases.
- An independent SQLite query selected the history by the submitted instance and matched both expected routes.
- The complete monorepo and native cross-platform verification remain open.

## Sources

- [Portable undo owner fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/undo-command-owner.json)
- [SQLite oracle](verify-command-admission.py)
