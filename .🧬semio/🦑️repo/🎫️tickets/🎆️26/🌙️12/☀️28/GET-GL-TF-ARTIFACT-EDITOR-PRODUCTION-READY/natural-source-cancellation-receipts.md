# Natural-source cancellation receipts

The manifest-declared natural-source sender now checks that a successful completion received during cancellation belongs to its active transfer before accepting the outcome. The same receipt validation checks the owner, sequence, command kind, byte extent, operation and generation, receiver instance and the absence of a page index on a completion. Other interim phases retain their existing handling during cancellation.

The nine portable fixture rows cover a genuine late completion and eight individually mismatched fields. Each mismatch previously published a completed result. The current sender preserves the original cancel result and withholds the unrelated notice. The full 24-case sender suite passed, including the 100 MiB paged transfers, the 200 MiB bounded-memory fixture and existing cancellation paths. This sender is adjacent to the glTF import handler and has its own manifest requirements.
