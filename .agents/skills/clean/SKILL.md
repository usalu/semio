---
name: clean
description: >-
  Clean the workspace of ticket junk, misplaced emoji paths, and oversized build
  artifacts. Triggers clean, cleanup, tidy — execute immediately.
---

# Clean

**Any trigger (`clean`, `cleanup`, `tidy`, `@clean`) = do it now.**

- **No** planning, preamble, or questions.
- **One** assistant turn: run clean, then reply with the command summary only.

## Execute

```bash
repo ./📜️script.ts clean
```

Dry-run only when the user explicitly asks:

```bash
repo ./📜️script.ts clean --dry
```

## What it removes

1. **Misplaced emoji mounts** under `.🧬semio/` (corrupted `*repo` / `*tickets` names such as `🧑‍🦑️repo`, `🧑️repo`, `🪷tickets`) and a root-level `🦑️repo/`.
2. **Closed-ticket generated output** inside the recognized generated and run directories. The ticket purge policy protects tracked paths and active writers. Authored scripts, configuration and reports outside those directories stay with the ticket.
3. **Oversized ignored files outside tickets** discovered by their exact Git path. The workspace cleaner applies its configured size and protection rules before removal.
4. **Empty directories** — `repo ./📜️script.ts clean empty-folders` (and `clean marker-only-folders` for trees that contain only taxonomy marker files).
5. **Build artifacts** named `target`, `🎯️target*`, `dist`, `build`, `out` larger than **10GB**.
6. **Rust incremental caches** — a directory named `incremental` under the shared Cargo cache (including `canonical-architecture`) or another configured Cargo build/target directory inside the workspace, when that directory is larger than **1 GiB**. Crates with a `-working` session stay. Dependency units and uplifted artifacts stay.
Process lifecycle belongs to each actual execution or service owner. Workspace cleanup does not signal processes discovered by name, command text, parent links or a process-table census.

## What it never removes

- `.🧬semio/🗺️map` (map tiles)
- `.🧬semio/🌐hub`
- `.🧬semio/🔗space`
- `.🧬semio/🦑️repo/⚡️cache`, except rustc `incremental` directories larger than 1 GiB under its Cargo output roots
- `.cache/b/*`: the build cache partitions (`fixed.dmg` images, `image.json` receipts, mounted `m`), including orphan or retired images. Deleting one by hand is a recovery step (see `build`), never cleanup.
- The `🗑️generated` folder of any ticket that is open, missing or malformed. Only closed tickets lose theirs.

## Reply

Paste the `repo ./📜️script.ts clean` stdout (or stderr on failure) in one fenced block. No extra commentary.
