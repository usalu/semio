# 🗜️ History fold: plan and open protocol points

## Aim
Content is never lost; the oldest history gives way. Only the document's own size may hit the archive bound.

## Pure part (schema-free, `📡️spr/📜️history`, beside the archive writer)
`split_history(log, cut, acknowledged) -> { cut, head, tail }`

- Edits are ordered by `(hlc, id)`. `cut` is the first edit that stays. It is moved back (never forward) to the first edit that is: named by a `Commit` checkpoint (and so by any `Branch`, `Checkout`, `Repin` over it), tagged to a named line, reverted and still redoable, part of an open conflict, or not acknowledged by every known copy (`None` = single writer, all acknowledged).
- `head` = the edits before the cut plus the transitions restricted to them. `tail` = the others plus the transitions restricted to them.
- Restricting: `Revert` / `Reinstate` / `Supersede` keep only the ids of their side; an empty one is dropped. `Load` is dropped (the previous document of an import goes).
- **The one "at genesis" form:** a name of a folded operation (transition `dependencies`, `observed`, op `meta.dependencies`) is removed. Genesis is the implicit dependency of every operation. No record names a folded operation.
- New genesis = the snapshot the EXISTING load path produces from `(genesis, head)`; no second replay code. The result is `(snapshot.pack, tail)`.
- Deterministic (record order kept, same encoder) and idempotent (a second split at the same cut has an empty head). Splitting at N then M equals splitting at M.

## K
Keep the newest K = 200 edits; fewer if their encoded size exceeds a quarter of the bound (never fewer than 1). Trigger: archive above half of the bound.

## Laws
500 generated histories (edits, undo, redo, supersede, commit, branch, conflicts): content of `(genesis, log)` equals content of `(genesis', tail)`; the tail folds without refusal; every undo inside the tail gives the same content before and after; bytes identical over two runs; idempotence; N-then-M; size shrinks when the head is not empty. Then the same through the store with real mutations per artifact family (generic helper).

## Trigger and switch (local, single writer only)
1. Build `(genesis', tail)` in steps with progress and cancel. 2. Encode. 3. Open the new archive and compare its snapshot with the live one. 4. Write beside the old archive (folder event log: a new record; the old one stays until compaction) and only then switch the live store. A crash at any point leaves one complete record as the latest. 5. Undo ends at the fold; said once, en/de.

## Unsure, to be reviewed before the switch is written
1. **Re-delivery:** a folded operation that arrives again (folder echo, outbox resend) is unknown and would be applied twice. Proposal: the tail carries a fold record `{through hlc, folded ids' digest}`; admission drops any operation with `hlc <= through`. Needs a new record kind, or an edit-free transition.
2. **Clock:** new operations must get `hlc > through`; seed the clock from the fold record.
3. **Live store:** swapping genesis under a mounted store: replace through the document load path (new incarnation, selection and undo cursor reset) or in place? Proposal: load path.
4. **Members (composed children):** each member log folds on its own; a parent checkpoint pin of a child stops the child's cut.
5. **Multi-user:** no copy knows what all others confirmed. The hub decides: a `Fold{through}` transition it orders; copies apply it at that position. Until then hub documents are not folded (stopgap notice only).
6. **Time-travel / export of history** ends at the fold; is that acceptable for checkpoints-free documents?

## Review by a29f6806373453bf7 and what changes (supersedes the points above where they differ)
- Switch: admission is held, or the log's sequence is rechecked atomically right before the switch and what arrived is appended to the tail.
- Re-delivery: admission by MEMBERSHIP. The fold record keeps the folded operation ids (`HistorySplit::folded`), never an `hlc <= through` rule and never only a digest.
- Single writer is not given by a folder binding: fold only when every record is this writer's and the folder holds what was last written; a foreign actor refuses the fold.
- Cut rules added in the pure part: one gesture (`group_id`) or transaction is never split; no undo, redo or supersession has targets on both sides, or is issued after the cut against a head edit.
- Stated limit: the first checkpoint stops the cut, so a document with checkpoints shrinks only up to it (folding checkpoints is a later step).
- To confirm before the switch: nothing computes an id, digest or signature over op `meta.dependencies` / `observed` (transition ids are hashes of the ORIGINAL payload and are kept as names when a payload is restricted).
- Law: compare the exported file, not only the snapshot. The write is one PUT that replaces the file; crash safety rests on the server's atomic replace.
