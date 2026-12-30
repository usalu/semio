# Retained 3D Duplicate widget leaves

The owned wire transaction now builds paid reverse-order `ConnectSynapse`, `MoveWidget`, and `CreateWidget` leaves. Widget indices are the original insertion start plus the retained packet index. Placement uses the source-ranked placement cursor and the existing 24-unit offset; missing placement produces no move. The real text-copy worker owns the copied ID until it closes, before the retained widget can move into its create leaf. The complete buffer must be reversed under paid turns before its slice can be borrowed, and the original source revision is checked at normal transaction steps.

Cancellation closes the text owner before retiring a partially held widget and ID through `ControlledRetirement`; the transaction cannot finish closure until this child is terminal. This is implemented but not yet proved by an actual partial-owner runtime test. The cancellation fixture exercises only the pure custody guards and the independent model, not the native text or retirement effects.

Bounded verification: the independent graphlib widget/cancellation oracle passed 9 cases, mutation-output order oracle passed 4, wire-leaf oracle passed 3, and tree-sitter parsed all affected Rust sources. Native Rust compilation and native fixture execution were not run while compiler capacity is reserved; parsing does not establish type correctness or effect accounting.

The Duplicate command remains unmounted. Complete transfer into the owning graph transaction, revision-bound publication, inverse/history receipt, runtime cancellation across active text work, and undo must be established before mounting or claiming a visual trace.
