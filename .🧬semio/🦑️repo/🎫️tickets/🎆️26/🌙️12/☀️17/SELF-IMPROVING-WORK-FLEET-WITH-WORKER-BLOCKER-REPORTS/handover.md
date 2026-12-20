# 🤝️ Handover: Self-Improving Work Fleet

Paste the prompt below into a new coordinator session on g1-server.

---

You are continuing as the coordinator of the semio work fleet (workers g1-m01…m22, coordinator g1-server = this machine). Read `/Users/ueli/Documents/semio/CLAUDE.md` first and obey it strictly. Pay particular attention to these rules:
- no git commands that modify the tree;
- re-read a file before you edit it, because the worktree is shared and replicated live;
- paths ≤256 chars;
- schema-first;
- en+de texts;
- no compat layers;
- never `repo dashboard`;
- never a broad `pkill`.

## Goal (unchanged, from the user)
The fleet must improve itself:
- Workers report every blocker, with a fix suggestion, automatically and in parallel with their work.
- The coordinator reads the ranked blockers and decides which fleet-wide, long-term clean fixes to make.

Model use:
- Opus coordinates in the main chat.
- Sonnet agents do medium and high complexity execution.
- Haiku agents do read-only audits.

Never idle, never wait on the user, and fall back to native tools when repo tooling fails. Done means:
- the whole fleet works and runs the fresh binary;
- workers report through the mechanism;
- the open blockers are fixed.

## Ticket
- **Folder:** `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/`
- **Open or closed:** agents have closed it several times. Run `ticket_reopen` before the final `ticket_close`, and pass the full file list from all the round reports.
- **`summary.md`:** the authoritative state. Read it first; sections run through "Rounds 9–10".
- **Round reports:** each round has its own markdown file in the folder, for example `*-round7.md`, `*-round8*.md`, `*-round9.md` and `*-round10.md`. Each lists the files it changed.

## Mechanism (built and live)
- **Blockers domain:** `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/`.
  - Logs are event-sourced, one per origin: `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`.
  - Every event line carries a checksum: the sha256 of `schema\0sequence\0id\0kind\0` followed by the raw data.
  - The CLI is `repo blocker list|show|report|confirm|triage|resolve --resolution "…"`. The MCP equivalents are `blocker_*`.
  - Always set `SEMIO_LANGUAGE=en`.
- **Worker auto-reporter:** `…/🛰️sidecar/🚦️ready/📣️blocker-report/`, made of schema, TS, Python oracle and vectors.
- **Readiness view:** `SEMIO_LANGUAGE=en repo fleet why-not-ready`.
- **Inspecting a worker:**
  - `repo fleet mesh call <origin> status`;
  - `repo fleet mesh call <origin> listing|read --input=<json>`;
  - the store at `/Users/Shared/semio-store/v1/origins/<origin>/`, holding `ready.json`, `attest.json`, `activity.json`, `heads.json` and `ready-log-<stage>-failed.txt`.
- **Offload:** `repo fleet run --on <origin|any> test-file <path>`. A refusal names the predicate that excluded each worker.
- **Healer:** restarts dead readiness loops, re-enables paused sync, repairs divergence through a bounded `reassert-authority`, and reports operator-only states once.

## State at handover (12-20, 15:20)
- **Installed generation on g1-server:** `1ae43ede`.
- **Green receipts:** the newest is `001797772895896-db9061cfe1704693.json` in `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/`. The heal watcher probably published it after my last attempt.
- **Not yet installed:** the round-10 code. My installs since 08:00 failed for three reasons:
  - **Peers' half-landed Rust edits:** `retained_output` in job-failure, then `owned_growth::delivery` in build-scheduler. Both compiled minutes later.
  - **External SIGTERMs:** the sender is unknown. My background shell got exit 144.
  - **The last detached attempt:** it ended "cancelled" with exit 130 at 11:03, one minute after it started. It probably joined a heal-elected flight, which was then cancelled.
- **First action:**
  1. Check whether `~/.local/share/semio/repo/current.json` now names a generation newer than `1ae43ede`.
  2. If it doesn't, run `SEMIO_LANGUAGE=en repo run repo-mcp:install` detached (`nohup … &`) and log it under the scratchpad.
  3. Round 10 adds the in-flux recapture and retry to the door. Once it is installed, installs stop failing on peers' half-landed edits.
- **Fleet readiness:** 5–9 workers ready, swinging with transient peer edits. The ready set has included m02, m03, m07, m10, m11, m13, m14, m15 and m17.
- **Operator only (do not loop on these):**
  - m01 has its readiness roles off (g1-server-1071).
  - m22's replica start stalls silently for 90 s, which looks like a macOS consent prompt.
  - m09 was never enrolled.
  - m19 is retired.
  - Machines silent for hours (m05, m08, m12, m18, at times m15 and m20) are reported by `why-not-ready` with their ages.
- **Open blockers to triage next** (`repo blocker list`):
  - g1-m13-426: "Original physical body, drain and cleanup settlement failed …", 148x;
  - g1-m21-60: `existing-native-image-inactive` on `~/.l/3f08/x/p`; the remount fix is in the tree but unproven;
  - g1-m03-190: directory partition capacity;
  - g1-m02-99: host commitment target is the leftover of an earlier birth;
  - g1-m13-259: failed to load manifest for workspace member;
  - g1-m06-9: placeholder directory;
  - g1-m03-40: native compile fallback, repo:install 101;
  - g1-m21-22: stage gone with no exit file;
  - g1-server-1114: unattributable `x/p` lease holder.

## Known residuals
- **Typecheck:** still red in files under other tickets' in-flight edits: the remote-operation policy refactor, the reclaim contracts removed in commit 773, missing `.d.mts` for the held-release `.mjs` files and `🧹️disk-sweep`, and the placed-images export. See `typecheck-round9.md`.
- **`json-reach` checker:** it does not understand comma-chained `const` declarations that shadow an import. It flagged a false positive, and the fix was a rename, not a checker fix.
- **Divergence detector:** it names only buckets for heads outside both samples. The Bun twin engine does not publish `heads.json`.
- **Install duration:** about 60 min, dominated by CPU starvation (2 of 10 cores at load 29) and by source admission of 593 crates. Speeding up source admission for unchanged crates is open.
- **`test-file` budget:** the default stays 3072 MB until a file has a measured peak.

## How to work
- Dispatch one Sonnet agent per blocker family, several in parallel. Brief each one with the CLAUDE.md rules, the ticket folder, the reports to read, the exact blockers and logs, "fix at the root, add tests, resolve blockers, write `<topic>-roundN.md`, do not close the ticket, do not run repo-mcp:install".
- Install yourself after each batch, detached. Then verify with `why-not-ready`, `repo blocker list` and an offload (`repo fleet run --on any test-file <small test>`).
- Native fallbacks:
  - cargo: `/private/tmp/claude-501/s/799546509126/scratchpad/cg.sh <cargo args>`;
  - bun: `~/Library/Caches/semio/runtimes/bun/*/bun test --timeout 200000 ./<explicit file path>`, run from the repo root. Bun collects only `*.test.ts` from a directory, so always pass `🟦️.ts` tests by explicit path.
- Housekeeping is allowed without asking:
  - kill leaked test processes, for example temp `entry-takeover-promotes` replicas;
  - stop stale old-binary `repo cache gc` collectors;
  - detach test images that belong to dead processes, never under `~/.l/` or `.cache/b/`.
- At the end:
  1. Update `summary.md` with the new rounds.
  2. Delete `🗑️generated` if it exists.
  3. Run `ticket_reopen`, then `ticket_close` with the summary and the full file list.
