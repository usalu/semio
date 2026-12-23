---
name: micro-commit
description: >-
 Instant WIP micro-commit. Triggers g, go, c, commit, +1, bump — execute immediately, no reasoning.
 Default level from micro-commit.json (prepare-only). Reply with commit message only in one ``` fence; preserve every newline from stdout.
---

> **ARCHIVIST MACHINE ONLY.** This repo is a shared worktree edited live by a fleet of machines (see the root `README.md`, "Shared worktree"). This skill runs git commits and applies **only on the designated archivist machine**. Fleet workers must **never** run it, whatever trigger text they see (`g`, `go`, `c`, `commit`, `+1`, `bump`): a commit is replicated and would reach every machine. If you are not on the archivist machine, stop and do nothing.

# Micro Commit

**Not bundle commit** — no bundle scope lines, no `🎆️YY🌙️MM☀️DD` day sections, no per-bundle or per-day metrics on headers. One timestamp line (`🎆️…⏰️…`) plus bullets; script adds a **`📊️metric` footer** (`📃uloc` + `💾size`) at the end. For squashed bundles with per-area and per-day metrics, use `.agents/skills/commit/SKILL.md`.

## Rule (always)

**Any trigger (`g`, `go`, `c`, `commit`, `+1`, `bump`, `@micro-commit`) = do it now.**

- **No** planning, preamble, recap, or postamble.
- **No** visible reasoning, todos, or questions.
- **No** describing what you are about to do.
- **One** assistant turn: run the commands below, then reply with **only** the final `prepare` stdout inside a single ` ``` ` fenced block (or stderr on failure, same fence).

## Level (set once, then repeat)

1. **First trigger in this chat** (or if the user named a mode): read `.repo/🧑️‍💻️/{alias}/micro-commit.json` → `level` (default `prepare-only`). Remember it for this conversation.
2. **Every later trigger** (`g`, `go`, `c`, …): use **the same level** again. Do not re-read config or re-ask.
3. **Override only** when the **current** user message contains `gc` / `commit!`, `gp` / `push!`, or `g.` / `prepare!` — pass that token on the `prepare` line.

## Execute (every trigger, no variation)

Run **`diff` then `prepare`**. Do not stage. Do not run `micro-commit stage`, `git add`, or `git add -A`.

```bash
repo micro-commit diff
```

`diff` prints a **bounded digest of the index**, never the raw patch: a checkpoint spans thousands of files and millions of lines, so the digest's size depends only on its row and byte budgets. It holds, in order:

1. the tally (`×files +added -removed A created M modified D deleted`),
2. the **areas the bullets must cover** (the same areas `prepare` checks),
3. the bullets the script adds by itself for new tickets (do not repeat them),
4. a **tree** of at most 80 rows whose heaviest folders are opened first (a row ending in `/` is a closed folder),
5. **excerpts** (≤48 KB): ticket plans first, then ticket notes, skills/READMEs/features, schemas and focused edits, one per folder group.

Read it **silently** (do not paste it to the user). Unstaged and untracked paths are not part of this commit. If stdout is empty, do not invent bullets and do not stage anything to create a diff — run `prepare` with empty stdin and reply with its error fence.

When an area is unclear, drill down instead of reading everything — each call is bounded too:

```bash
repo micro-commit diff [--rows N] [--bytes N] -- <path>…
repo micro-commit diff --patch -- <path>…
```

`--patch` prints the raw patch of the named paths only and refuses to run without paths. Never read the whole raw patch (`git diff --cached`).

When the digest is non-empty, write 1–8 bullets from **this** digest only — not chat memory. **Cover every listed area** (see below)—the script rejects commits that skip an entire area. **Sort by impact**: highest-impact bullet first, then descending (never alphabetical or file-path order); the tree's weights (`×files`, `+`/`-` lines) show where the bulk of the change is. For each line, choose **whatever single emoji best fits that specific change** (no fixed palette).

```bash
repo micro-commit prepare [gc|gp|g.] <<'EOF'
{emoji}{highest-impact change from the diff}
{emoji}{next change}
EOF
```

(`prepare` uses the index as it already is and does not run `git add`. Success prints **only** the commit message on stdout.)

**Metrics:** the footer counts the **index** (what the commit records). Every blob is counted once and cached by object id in the git directory (`compose-metrics-blobs`), so after a commit only the changed blobs are counted and `prepare` costs one `git diff --cached --numstat` plus seconds. Only the first run on a machine (or after the cache file is deleted) reads every blob; it reports `scan` progress on stderr and stops on cancel. `repo micro-commit metrics` prints the footer alone without preparing anything. Never start a second `prepare` while one is running, and never interrupt solely because stdout is quiet.


## Your reply

| Result           | Reply                                                                                                                                                                                                                                                    |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `prepare` exit 0 | **Only** one fenced block with **stdout alone** (subject, timestamp, bullets, blank lines, **📊️metric** block, Signed-off-by). **No** title, **no** `##` headers, **no** `[micro-commit]` lines, **no** staged path lists, **no** prose outside the fence. |
| exit non-zero    | Re-run `prepare` **without** `2>/dev/null` if needed; reply with **only** one ` ``` ` fence around the error text. No headers or commentary.                                                                                                             |

## Message schema (script — paste verbatim)

`prepare` prints a **fixed multi-line body**. You only author bullets; the script adds everything else. **Never** hand-write, shorten, or “fix” any line.

| Line  | Role                            | Pattern                                   | Example                        |
| ----- | ------------------------------- | ----------------------------------------- | ------------------------------ |
| **1** | **Subject** (GitKraken summary) | `{emoji}{alias}🎆️{YY}🌙️{MM}☀️{DD}🚩️{NNN}` | `🐙️ueli🎆️26🌙️06☀️04🚩️300`      |
| **2** | **Timestamp** (wall-clock now)  | `🎆️{YY}🌙️{MM}☀️{DD}⏰️{HH}⌚️{mm}⏱️{ss}`    | `🎆️26🌙️07☀️17⏰️14⌚️20⏱️03`     |
| 3…    | **Bullets**                     | `{emoji}{description}`                    | `🧭️Introduce semio cargo CLI…` |
| …     | **📊️metric** block               | script-only                               |                                |
| last  | **Signed-off-by**               |                                           |                                |

**Line 1 rules (critical):**

- `{emoji}{alias}` = contributor (`🐙️ueli`).
- `🎆️YY🌙️MM☀️DD` on line 1 is the **WIP epoch** since the last bundle squash tag (`🐙️ueli🎆️26🌙️06☀️04🚩️`) — **not** today’s calendar date.
- `🚩️NNN` is a **three-digit** counter (`001`…`999`) bumped from git history. GitKraken may display only `NNN` in the panel; the prepared message still uses the **full** line 1.
- Line 2 is always **now**; its date may differ from line 1’s epoch day.

**Wrong prepare output** — re-run `prepare` (do not paste): line 1 uses **today’s** date with `🚩️001` while recent commits are already numbered (`152`…`299` or `…🚩️151`); line 1 is missing `🎆️YY🌙️MM☀️DD🚩️NNN`; or the message has no `📊️metric` footer block. Missing metrics is a hard failure, never a valid prepare result.

### Newlines (required — GitKraken / `git commit` need them)

- **One stdout line = one line in the fence.** Never collapse the message into a single paragraph or one long wrapped line.
- Paste **verbatim**: same order, same `\n`, same **blank lines** stdout prints (e.g. empty line before `📊️metric`, empty line before `Signed-off-by:`).
- **Forbidden:** joining lines with spaces; bullet lists with `-` prefixes; hard line breaks only at 80 cols; “cleaning up” spacing; omitting empty lines stdout included.
- Opening ` ``` ` on its own line → **raw multiline body** → closing ` ``` ` on its own line.

Example shape (each line is its own line in the fence):

```
🐙️ueli🎆️26🌙️06☀️04🚩️300
🎆️26🌙️07☀️17⏰️14⌚️20⏱️03
🪣️First bullet from stdout
📊️metric📃uloc💯️803k📈️11➗️0.001➕️12✏️3➖️1🟰️16
📊️metric💾size💯️10.4GB📈️82MB➗️0.008➕️81MB🟰️81MB
📊️metric🟦️typescript📃uloc💯️803k📈️11➗️0.001➕️12✏️3➖️1🟰️16
📊️metric🟦️typescript💾size💯️4GB📈️5MB➗️0.001➕️5MB🟰️5MB

Signed-off-by: Name <email@example.com>
```

## Bullets (you)

- From the **current** `diff` digest (and any drill-down) only; precise; not path-only (`Update foo.ts` forbidden).
- **Cover every staged area (required):** one bullet minimum per area the digest lists under *areas the bullets must cover*. Areas the script checks:
  - **ticket `*.plan.md` files** — plans are **high impact**; summarize what the plan decides or enables (read the diff, not the filename alone).
  - **`framework/` / `puzzle/` / `compose/` / `cad/` / `ui/` / …** — product/runtime behavior.
  - **`repo/`** — hooks, CLI, MCP, micro-commit, tooling.
  - **`.agents/`** — skills/rules (except pure `SKILL.md` tweaks bundled with larger work—still mention the skill change if it is part of the story).
  - **`.devcontainer/`** — environment/bootstrap.
  - **Anything else staged** — include it; do not cherry-pick only “code” and drop plans, config, or infra.
- **Order by impact (required):** line 1 = biggest user or system effect; each next line = strictly lower impact. A new **ticket `*.plan.md`** often belongs in the top 1–2 bullets when it defines the approach for the rest of the diff.
- New tickets: script adds `{emoji}{title}` from `ticket.json` — do not duplicate.
- Format: `{emoji}{summary}` — each line **starts with the emoji** (no leading `-`), **no space** after the emoji (words inside the summary may use spaces). Example: `🗺️Fix north-up tile affine`, not `- 🗺️ Fix …` or `🗺️ Fix …`.
- **Emoji choice:** one leading emoji per bullet — the **most accurate** for _that_ description (read the diff; vary emojis across lines). There is **no** approved list.
- **Reserved (never on bullets):** `🎆️` (calendar timestamp line only), `📊️` / `🔢️` (uloc block), `🚩️` (subject counter). Do not paste `🎆️YY🌙️MM☀️DD…` date patterns into bullets.

## Script (deterministic)

Counter (from formatted `…🚩️NNN` **or** numeric GitKraken subjects + WIP epoch from history/tags), timestamp line, bullets, **📊️metric** metrics (repo totals `📊️metric📃uloc…` then `📊️metric💾size…`, then per-language pairs `📊️metric{emoji}{slug}📃uloc…` / `📊️metric{emoji}{slug}💾size…` — optional `📈️`/`📉️` net (`➕️−➖️`), `➗️` percent change vs previous bloc (*100), then `➕️` `✏️` `➖️` `🟰️` with zeros omitted; **🟰️** = ➕️+✏️+➖️; languages sorted by uloc bloc), Signed-off-by, validation, GitKraken files. You only author bullets; do not hand-write the metrics block or line 1.

No git hooks are installed by this repo (root `README.md`, "Shared worktree"); `repo ./📜️script.ts setup git` only removes legacy hooks. If GitKraken keeps showing the last message, reopen the Commit panel. Run `g` / `prepare` for the next change set.

## GitKraken (do not mention unless commit fails)

Line 1 = full `🐙️ueli🎆️26🌙️06☀️04🚩️300` (panel may show only `300`); line 2 = timestamp; then bullets and Signed-off-by. Reopen Commit panel or **WIP** if stale.

## Branch

Archivist on `main` only (linear history). No `wip`/`dev` branches, no feature branches, no pull requests.

## Forbidden

Reasoning in the open, codebase search, tickets MCP, goals, `gh pr create`, `micro-commit stage`, `git add`, staging unstaged or untracked paths, hand-editing counter/timestamp/Signed-off-by, inventing bullets without reading this turn's diff, bullets sorted by file name or diff hunk order instead of impact, **omitting whole staged areas** (especially ticket plans or repo infra) while only describing unrelated tweaks, leading `-` on bullets, a space after the emoji (`🗺️ Fix …`), reusing one emoji for every bullet when the changes differ, **reserved lead emojis** (`🎆️` `📊️` `🔢️` `🚩️`) or copying the `🎆️YY🌙️MM☀️DD` date pattern into bullets, **stripping or merging newlines** in the fenced commit message reply.

Related: `.agents/skills/merging/SKILL.md`, `.agents/skills/commit/SKILL.md`.
