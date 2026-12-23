# Brief for raster sessions (2026-12-22, second phase)

Read `CLAUDE.md`, then `implementer-brief.md` in this folder. It applies, except for the section Builds, which this file replaces.
Work inside this ticket (`RASTER-PLUGIN-END-TO-END`, open). Do not open or close tickets. `X` is defined in the first brief.

## Goal
A production-ready pixel editor: every feature works from the visible control through command, mutation, undo, sync and saving, in English and German, by mouse and by keyboard, and stays fast. Finish features completely. A kernel nobody can reach does not count.

## Builds: everyone compiles what they write
- `check-raster-crates.sh check <log-name> <crate>...` and `check-raster-crates.sh test <log-name> <crate>... [-- <filter>]`. Run it in the background; it waits in the machine-wide capacity queue. Never start cargo another way.
- The machine has 16 GB. One session has at most one build queued at a time. Name only the crates you changed, not the workspace.
- Compile after each slice, not at the end. Only errors in your own files are yours; report others to their owner.
- Never leave the shared tree broken: when you add an enum variant or a field, add every match arm and initializer in the same batch.
- Admission limits: 262,144 source bytes, 32 files, 4,000 active lines per crate. New features get their own crates. After adding a crate run `repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path <raster Cargo.toml>`.

## Agents
- Medium and high complexity work: Sonnet, effort medium. Read-only exploration, audits, small mechanical work: Haiku, effort medium. At most 4 agents at once per session.
- Give agents disjoint files. The session itself edits the shared registries.

## Shared registries
`🔌️app-assembly`, `🔁️action-bridge`, `🎭️modes/✏️edit`, `📌️panels/🔍️inspection`, `🗣️terminology`, `🧬️mutations/🦀️.rs` and its schema leaves, `🖥️app`, raster `Cargo.toml`, `📋️build-owners.json`: every session needs them.
Claim with `claim_add` right before the edit, make a small exact edit, release right after. If a claim is refused, do something else and retry; do not stop.
The claim list lags: released claims can stay listed for a long time. So, for claims held by one of our four raster sessions or their agents only: if the file has not changed for 5 minutes, re-read it, make a small exact edit, and tell the holding session. Never do this with a claim of anybody else (`raster-s4a`, other tickets, other machines), and never for a rewrite or a move of a file.

## Limits that hold for everybody
- No git command that changes the repository or the worktree. No worktree, no branch, no commit.
- Do not delete files, stores, volumes or processes that your own session did not create. If one is in the way, say which and why in your report and work around it.
- If a tool or a safety check refuses something, do not look for another way to do the same thing. Report it.

## Report
Write `notes-<topic>-phase3-2026-12-23.md` here as you go. Say what was compiled, which tests ran with their real results, and what is not verified. Finish with the same in your last message.

## Build round (from 2026-12-23, 02:15)
Builds take half an hour, and edits made in the meantime break them. Until the coordinator ends this round:
- raster-build runs the only build: `check-raster-crates.sh check round-<n> all`, then the tests. Every other session cancels its own waiting builds, by its own task or pid only.
- Nobody edits Rust sources or manifests while a round runs. Finish a half-done edit first, so that the tree is consistent, then report "frozen" to raster-build.
- After a round, raster-build sends each session its errors. The owner fixes them, checks every use by reading, and reports "fixed". The next round starts when all have reported.
- Work that touches no Rust continues: TypeScript tests, notes, the list of browser checks, reviewing your own code against the brief.
