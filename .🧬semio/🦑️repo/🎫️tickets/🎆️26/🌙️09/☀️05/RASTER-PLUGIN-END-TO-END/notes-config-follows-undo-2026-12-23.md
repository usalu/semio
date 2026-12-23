# Session config that follows its document edit (framework, opt-in), 2026-12-23 (raster-colour)

**Not compiled.** The shared scenarios pass in TypeScript (immer); the Rust law has not run.

## Declaring it

In the app's `ArtifactEditor` (or `ArtifactApp`) implementation:

```rust
fn config_follows_document_edit(verb: &str) -> bool {
    matches!(verb, "transformSelection" | "nudgeLayer")
}
```

Nothing else. `verb` is the action id of the command. The command must publish its config rows in the **same** `Emit` as its artifact mutations, through the retained operation route (mounted typed operation). The rows must be absolute setters ("set the selection to X"): the check is `row.inverse(current)` contains `row`.

Raster declares `transformImage` (crop, rotate, flip, resize), `transformSelection`, `nudgeLayer`, `deleteSelection` (`✏️editor/🖥️app/🦀️.rs`). Geometry's two verbs are already in that list.

## Rules it keeps

- Undo publishes the earlier value only while the config still holds what the operation wrote; redo only while it still holds what undo restored. A newer choice stays.
- Only this person's own operations are recorded; another person's edit never changes this person's config.
- **It does not survive saving and reopening.** The record is instance memory (the last 64 edits). Keeping it would need a new persisted row, so it was left out.
- No app that does not declare a verb changes behaviour.

## Where

`🔌️plugin/🧵️instance/🏪️stores/📥️staging/🪞️config-followers` (logic, law, fixture). Hooks: typed-operation publication (record), history route and revert (reserved routes), deferred history step (time travel), `transaction_undo`/`redo`.

## Not covered

- A verb published through the direct `dispatch_emit` route, or a child-group history action on a path without these hooks, records nothing.
- `cut` publishes no config row, so there is nothing to restore; `deleteSelection` neither.
- No test drives a real app instance through undo: the law covers the rules, not the hook points. Browser check: select, rotate, undo (selection back), redo (rotated state, selection gone); select something else before undo (it stays).
- Crop and rotate still drop the selection instead of turning it with the image.

## Fresh-agent review, 2026-12-23 (reading only, nothing compiled)

Verified by tracing: two people on one document, redo after a changed selection with repeated cycles, and verbs that declare nothing.

Fixed afterwards:
- A delayed undo (replayed over turns) followed without the identity Work lender, and a failure there skipped the history bookkeeping. It now follows last, with the lender.
- A second publication into one edit replaced the first inverse. The first inverse now stays (shared fixture scenario added; TS passes).
- A follow failure after a history move returned before the composition pins were closed. It now takes the route's own refusal path. An empty inverse is skipped.

Left open:
- The same person in two instances: an undo made elsewhere is followed here only at the next local history action, and only if the setting is unchanged.
- Config rows published through `dispatch_emit` (agent transactions, task resume) are not noted. Not traced whether raster commands reach it.
- `deleteSelection` is declared, but delete and cut publish no config rows, so there is nothing to restore. The declaration is inert.
- Closed: "unchanged" now compares a revision per setting (the config row's variant) as well as the value, so selecting and then deselecting counts as a change. Writes that bypass the typed publication unit move no revision.
- Only rows that set a value can follow (noted on `record`).
