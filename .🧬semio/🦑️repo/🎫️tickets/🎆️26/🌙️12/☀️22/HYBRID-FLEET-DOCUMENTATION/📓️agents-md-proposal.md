# Proposed text for `AGENTS.md` files (waiting for the user's OK)

`CLAUDE.md` is a link to `AGENTS.md`, and the rules forbid editing `AGENTS.md` without an explicit request. Nothing below is applied.

## 1. Root `AGENTS.md`

Replace the block from `- The repo is one conceputal shared worktree …` up to and including `- You MUST NOT use git worktrees: …` (inside `You MUST work simultaneously with others on the same files.`) with:

```markdown
  - The repo is one conceptual shared worktree which is a hybrid between synchronous and asynchronous.
    - You MUST read `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📓️hybrid-model.md` before your first edit. It is the only authoritative description of the model, its current state and its goal.
    - You MUST work on the same work-in-progress (wip) version.
    - You MUST land changes synchronously as one complete set if they only work together (crate updates, a manifest with its lock file, a new file with the line that names it, a schema with all its consumers).
      - You MUST stage the set, check it with `repo land check` and land it with `repo land`.
      - You MUST NOT save parts of such a set into the live tree.
      - Complete sets MUST reach everyone as fast as possible.
    - You SHOULD make small independent changes asynchronously.
      - You MUST save only finished edits.
      - You MUST batch edits of widely used crates to not break ongoing builds on other workers.
    - You MUST NOT assume that others already have your change or that you have theirs. A change can take from a second to more than half an hour to reach a machine.
    - You MUST NOT create a placeholder or remove the import if an import or manifest arrived before its file. You MUST check `repo replica status` and wait.
    - You MUST NOT run `repo replica confirm`, `undo`, `restore`, `quarantine` or `intend` without the explicit instructions from the dev.
    - You MUST only keep packages from the latest version in cache.
  - You MUST NOT use any git command that modifies the repository or the working tree, such as `git commit`, `git stash`, `git stash pop`, `git checkout`, `git switch`, `git reset`, `git clean`, `git restore`, `git rebase`, `git merge`, … because changed files, commits and refs are replicated to all machines, so others will lose their work. There are no branches, pull requests or merges and no git hooks are installed. `HEAD`, `packed-refs`, `refs` and `objects` of `.git` are shared, the rest of `.git` stays local.
    - Exception: the single archivist machine, when you are explicitly told that you run on it, commits the replica to `main` (linear history), tags releases and pushes, only through the `commit` and `micro-commit` skills. It still never branches, merges, rebases, stashes or checks out.
    - You MUST NOT use git worktrees: the shared worktree is the only one, and a second worktree would be replicated or fall out of sync.
```

What changes:

| Old | New | Why |
|---|---|---|
| "`.git` is never shared" | names the shared part | `git_shared` in `🚧️boundary/🛂️policy/🦀️.rs` shares it on purpose |
| "replicated to all machines within about a second" | no fixed time | more than 30 minutes seen on g1-m15 on 2026-12-22 |
| "You SHOULD NOT use any git command that modifies …" | "MUST NOT" | commits and refs reach every machine. This is stricter than today, so please decide |
| "Meaningful changes MUST synchronize as fast as possible. Changes MUST be batched …" | says which change goes which way | the two sentences could be read as contradicting each other |

## 2. `🧰️framework/🛍️products/🦑️repo/AGENTS.md`, section `### 🔀 Version`

1. After the first paragraph, add: ``How changes travel between machines, today and as a goal, is defined in the [hybrid model](🔨️modules/🤝️shared-worktree/📓️hybrid-model.md).``
2. In the diagram, replace `edits are replicated live, last writer wins` with `edits are replicated, normally the later write wins`.
3. Below the diagram, remove the leftover lines ``repo->>-Contributor: ✅`` and the lone code fence after it. They break the rendering of everything below.
