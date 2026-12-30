# Rebaseline publication argument

The TypeScript `editedAfterRebaselineV1` in `🔁️replica/🛬️materialise/🟦️.ts` requires a fifth `published` boolean; the publish loop in `🔁️replica/🟦️.ts:2928` omits it. Its other caller passes `recordedContentV1(replica,path,sha256)`, which consults the path head and that path's store journals; a blob alone is not evidence that the path was published. The publish loop uses synchronous `prepared.forEach`, so a path/content-specific lookup needs to complete before that loop and remain paired with its prepared item.

The Rust counterpart `⚙️engine/🦀️.rs:484` calls `rebaseline_edit_verdict` first with `published=true`, then if needed hashes the file and asks `event_knows`. Its `event_knows` uses hashes of stored events globally, not a path-specific lookup. Therefore the language implementations differ for bytes published only under another path; do not describe them as exact twins.

Existing isolated regression: `🔁️replica/🧪️tests/🧭️rebaseline.ts:245`, “receive-only publish restores older content already published at that path”; it creates private `mkdtemp` worktrees and store. Run with managed light Bun, `bun test ./<that path> -t 'receive-only publish restores older content already published at that path'`. This inspection made no replica edits and did not connect to a daemon.
