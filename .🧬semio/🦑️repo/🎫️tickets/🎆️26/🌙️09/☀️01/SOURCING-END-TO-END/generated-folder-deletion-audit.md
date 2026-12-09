# 🔎️ Audit: who can delete a ticket's `🗑️generated` folder

Scope: read-only investigation of the deletion of
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated` between 16:45 and 16:54 CET on 2026-12-06.
Ticket manifest: `🎫️ticket.json` says `"status": "open"`, mtime 2026-11-25 19:55:44 (unchanged since).
Root: `/Users/ueli/Documents/semio`. Module root below is `🧰️framework/🛍️products/🦑️repo/🔨️modules`, abbreviated `M/`.

## Bottom line

- Every whole-folder removal path found in the repo gates on the manifest status of the **working-tree** `🎫️ticket.json`, and every gate treats a missing, unreadable, unparsable or status-less manifest as not closed. None of them, given a stable `"status":"open"` file, removes a closed-ticket-only folder of an open ticket.
- The evidence trail rules out the local-output sweep. The audit log `.cache/f/local-outputs/audit.jsonl` (mtime 16:48:19 CET) has 1,496 rows for this folder, all `refused` / `open-ticket`, and zero `removed`, `failed` or `would-remove` rows anywhere. The last row is 15:48:19Z (16:48 CET), i.e. the folder still existed at 16:48 and the sweep refused it.
- The replica log (`~/Library/Logs/semio-fleet-replica.log`) shows no change to `SOURCING-END-TO-END/🎫️ticket.json`, so the status never flipped to `closed` during the window. The Go close/reopen path writes that file, so no close or reopen happened.
- Therefore the deletion came from a remover that writes no audit row and was run without a manifest flip: most likely an unlogged `repo clean` run (`clean` writes no `audit.jsonl` row; its removals are reported on stdout only), or a manual `rm`. The code paths that could do it are listed below together with the condition that would have to be false for each. I could not identify a single faulty line that deletes this folder with the manifest reading `open`. The most suspicious timing anchor is `M/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`, modified 16:53:19 CET, inside the window, and it calls the sweep with `requested: true`.

## Deletion paths for `🗑️generated`

### 1. `repo clean` (Rust, now the live implementation)

- Entry and collection: `M/📚️library/🧼️workspace-cleanup/🗑️removal/🦀️.rs:53-66`. Ticket folders are discovered first (`discover_ticket_roots` and `discover_ticket_folders`), then `ticket_generated_output_removals` runs per folder.
- Discovery: `M/📚️library/🧼️workspace-cleanup/🔍️candidate-discovery/🦀️.rs:58-60` (`skipped_name` skips only `node_modules`, `.git`, the repo cache, map, hub and space; `.cache` is NOT skipped), `:101-112` (every directory named `🎫️tickets` anywhere under the root), `:115-122` (depth exactly 4 = slug folder).
- Gate: `M/📚️library/🧼️workspace-cleanup/🔍️candidate-discovery/🦀️.rs:265-283`. Line 267 `if !ticket_manifest_is_closed(ticket) { return Ok(out); }`, then `walk_dirs(ticket)` finds every `🗑️generated` below the slug and plans it with `Selection::Generated` (line 275 onward), i.e. the whole folder.
- Manifest check: `M/📚️library/🧼️workspace-cleanup/🛡️protection/🦀️.rs:210-215`. Reads `🎫️ticket.json`, true only for `status == "closed"`. Fail-closed on read or parse error.
- Deletion: `M/📚️library/🧼️workspace-cleanup/🗑️removal/🦀️.rs:22-35` (`remove_path`), which re-runs `removal_protection` (`🛡️protection/🦀️.rs:268-316`) and the open-ticket check before `delete(path)`.
- Protection: `🛡️protection/🦀️.rs:234-260` (`open_ticket_generated_output_protection`) and `:268-316` (`removal_protection`). Both protect any directory on the path whose manifest is not `closed`. `:221-233` (`ticket_folder_for_path` / `is_ticket_folder_boundary`) uses `name.ends_with("tickets")` at exactly depth 4.
- Project step: `🛡️protection/🦀️.rs:~425-443` (`project_removals`). For `Kind::CargoIncremental` it returns BEFORE the open-ticket check (`:~431` is skipped). This is a bypass for `incremental` dirs under an open ticket's generated folder. It cannot remove the whole folder, so it does not explain this incident.
- TypeScript mirror (must agree with Rust, same gate): `M/📚️library/🧼️workspace-cleanup/🔍️candidate-discovery/🟦️.ts:~179-191` (`cleanTicketGeneratedOutputRemovals`, gate on line ~180), `:231` (`cleanPlanGeneratedDirectory`), protection `M/📚️library/🧼️workspace-cleanup/🛡️protection/🟦️.ts:283-295` (`cleanTicketManifestIsClosed`), `:315-367` (`cleanRemovalProtection`), `:~204-225` (`cleanOpenTicketGeneratedOutputProtection`), deletion `M/📚️library/🧼️workspace-cleanup/🗑️removal/🟦️.ts:36-55` (`cleanRemovePath`, `rmSync` recursive).
- Verdict: gate is status-correct. It writes no audit row. It is the only whole-folder remover that does not log to `audit.jsonl`.
- Condition that would make it delete this folder: the manifest read at scan time returns `closed`. With the observed stable `"status":"open"` file this is false.

### 2. Go ticket close (`CloseTicket`)

- `M/🎫️tickets/📦️packages/🐹️go/🔓️finish-reopen/🐹️.go:623`: `PurgeTicketGeneratedOutput(... Selection: PurgeGenerated, Apply: true, Closing: true)`. This runs only after `SaveTicket` has written `status: closed` (around `:600-615`).
- `Closing: true` disables the live-writer window in `planGeneratedOutput` (`:~300`, `if !options.Closing && snapshot.files > 0 && options.Now.Sub(snapshot.newest) < LiveWriterWindow`). Writers from `.cache/f/ticket-writers/<key>` are still checked (`:~350-360`, `options.Writers`).
- Manifest check: `🐹️.go:168-177` (`ticketManifestIsClosed`): reads `🎫️ticket.json`, requires `status == "closed"`.
- Verdict: correct gate; it deletes only after it wrote `closed`. Excluded by evidence: `ticket.json` mtime is 2026-11-25.

### 3. Go and Rust `ticket purge-artifacts`

- Go: `M/💻️client/⌨️cli/🧹️ticket-purge/🐹️.go:17-22` (`Selection: PurgeOversized`), command `M/💻️client/⌨️cli/🎫️ticket-command/🐹️.go:466-493`, alt path `M/⌨️cli/📦️packages/🐹️go/🎫️ticket/🐹️.go:405-419`.
- Rust: `M/⌨️cli/🧭️repo-cli/🚦️verbs/🎫️ticket-verbs/🦀️.rs:~149-171` (`ticket_purge_artifacts`, `PurgeSelection::Oversized`).
- Planner: `M/🎫️tickets/🔓️lifecycle/🦀️.rs:965-1014` (`plan_generated_output`), `:971` (`everything = selection == Generated`). With `Oversized`, the generated root itself is never removed (`:986`: `directory == generated && !everything` continue). Only subfolders above 10 MiB and files above 5 MiB go.
- Apply: `🦀️.rs:1023-1097` (`purge_ticket_generated_output`), gate `:1043-1046` (`ticket_manifest_is_closed` else `not-closed`), removal `:1086`.
- Go equivalent: `finish-reopen/🐹️.go:348-416`, closed gate around `:365`, removal `:416`.
- Verdict: cannot remove the whole `🗑️generated` folder in `Oversized` mode, and gates on closed. Excluded.

### 4. Local-output sweep (TypeScript, the only one that writes `audit.jsonl`)

- `M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts`, `sweepTicketGeneratedV1`: `statusOf` default reads `🎫️ticket.json` and maps via `localOutputTicketStatusV1`. Non-`closed` status leads to `trimOpen` (entries only, `decideLocalOutputTrimV1`) or refusal. Whole folder removal (`erase(folder)`) only if `status === "closed"` and the removal decision allows.
- Policy: `M/📚️library/🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts` `localOutputTicketStatusV1` (only explicit `closed` closes; missing, unreadable or status-less is `unknown`, protects). `decideLocalOutputRemovalV1`: `unknown` and `open` return refused. Schema `M/📚️library/🧼️workspace-cleanup/🏠️local-outputs/🧬️schema/🔣️.json` (`openCapBytes` 1 GiB, `openEntryIdleMilliseconds` 6 h, `pressureIdleMilliseconds` 30 min).
- Schema `Policy.names` contains both `🗑️generated` and `🗑generated` (without FE0F). The Rust and TypeScript clean sets (`CLEAN_TICKET_GENERATED_OUTPUT_DIRS`, `GENERATED_DIRS` in `🛡️protection`) only know `🗑️generated`. Coverage mismatch, not a cause here.
- Verdict: excluded by the audit log (no removal rows). Its only whole-folder path is closed-gated.

### 5. Other whole-tree removers that could touch the folder (not whole-folder for this ticket)

- `M/🎫️tickets/📦️packages/🐹️go/🗂️files-plan/🐹️.go:273`: `os.RemoveAll(src)` after copying a plan source directory. It is not gated on ticket status. It would remove only if a plan `source` pointed to the generated folder. No evidence of that.
- `M/🎫️tickets/📦️packages/🐹️go/🔓️finish-reopen/🐹️.go:723` and `🆕️create/🐹️.go:482`: `os.RemoveAll(draftPath)` for the drafts folder only.
- `M/🎫️tickets/🔓️lifecycle/🦀️.rs:740` and `M/🎫️tickets/📦️packages/🐹️go/🛎️service/🐹️.go:627`: delete a whole ticket directory (`ticket delete`), not the generated folder alone. Would also remove `🎫️ticket.json`, which still exists.
- Cache gc (`M/📚️library/🏗️build/🧹️cache-gc/`): operates on cache partitions, no reference to ticket output. Not a path.

### 6. Callers of the sweep that set `requested: true` (pressure rules, same status gate)

- `M/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts:147-148`: `sweepTicketGeneratedV1(workspace, {requested:true, dryRun, ...})`. File mtime 2026-12-06 16:53:19 CET, inside the window.
- `M/📚️library/🏗️build/🧺️fleet-collect/🔌️real/🟦️.ts:107`: same sweep with `requested:true`, `actor` collect. File mtime 10:36.
- These can only remove a folder whose manifest reads `closed`. They also audit each decision.

## Recent changes (mtime today unless noted)

| File (under `M/`) | mtime (CET) |
| --- | --- |
| `📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` | 16:53:19 |
| `🎫️tickets/🔓️lifecycle/🦀️.rs` | 07:41 |
| `📚️library/🧼️workspace-cleanup/🎮️command/🦀️.rs` | 16:17 |
| `📚️library/🧼️workspace-cleanup/🛡️protection/🦀️.rs` | 16:17 |
| `📚️library/🧼️workspace-cleanup/🗑️removal/🦀️.rs` | 16:08 |
| `📚️library/🧼️workspace-cleanup/🔍️candidate-discovery/🦀️.rs` | 16:03 |
| `📚️library/🧼️workspace-cleanup/🏠️local-outputs/🦀️.rs` | 16:01 |
| `📚️library/🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts` | 12:47 |
| `📚️library/🧼️workspace-cleanup/🛡️ticket-output-guard/🧬️schema/🔣️.json` | 12:47 |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts` | 12:47 |
| `📚️library/🧼️workspace-cleanup/🔍️candidate-discovery/🟦️.ts` | 04:35 |
| `📚️library/🧼️workspace-cleanup/🗑️removal/🟦️.ts` | 04:36 |
| `🎫️tickets/📦️packages/🐹️go/🔓️finish-reopen/🐹️.go` | Nov 29 |
| `💻️client/⌨️cli/🧹️ticket-purge/🐹️.go` | Oct 28 |

Working tree vs HEAD (`GIT_OPTIONAL_LOCKS=0 git diff --stat HEAD`, read-only): `🧼️workspace-cleanup/🎮️command/🟦️.ts` deleted (-145 lines) and its tests removed; `🗑️removal/🟦️.ts` -10; `🔍️candidate-discovery/🟦️.ts` -98 net. The TypeScript clean implementation is being replaced by the Rust one while both are on disk. Behaviour can differ between a TS run and a Rust run of `repo clean`.

## Faulty-condition candidates (could misjudge an open ticket)

1. Stale or foreign status read. Every gate reads `🎫️ticket.json` in the folder it is given. A copy of the ticket elsewhere under a `🎫️tickets` directory (`discover_ticket_roots` does not skip `.cache`) can produce a `closed` verdict for a different folder. This would delete that copy's output, not the canonical one, so it does not match this incident.
2. Fail-open on boundary detection. `ticket_folder_for_path` returns `None` for paths outside the root. In `open_ticket_generated_output_protection` (Rust `🛡️protection/🦀️.rs:234-260`, TS `cleanOpenTicketGeneratedOutputProtection`) a `None` owner is treated as "not protected". `removal_protection` still protects via the slug-boundary manifest on the ancestor walk, so this is fail-closed only if the walk reaches the slug.
3. Bypass for cargo incremental. The `CargoIncremental` kind skips the open-ticket protection (see 1 above).
4. Schema lets the owner and trim actors clear whole folders of OPEN tickets: `M/📚️library/🧼️workspace-cleanup/🛡️ticket-output-guard/🧬️schema/🔣️.json:16` (`owner`, open allowed, wholeFolder true) and `:20` (`trim`). `grep` found no caller passing actor `owner`, so this is latent. It also contradicts the sweep's own text ("its folder is never removed as a whole").
5. Go `Closing: true` disables the live-writer window at close (`finish-reopen/🐹️.go:~300`). Only relevant after `closed` is written.
6. Clean is unaudited. `repo clean` writes nothing to `.cache/f/local-outputs/audit.jsonl`, so a clean run cannot be proven or excluded from the log.

## Open items to verify (not verifiable read-only)

- Shell history and any agent transcripts for `repo clean`, `rm -rf` or the `clean` skill between 16:45 and 16:54 CET.
- Whether `disk-recovery/🔌️real/🟦️.ts` (edited 16:53:19) was being run or tested in that window.
- Whether a `repo clean` run used the TS or the Rust implementation (both are on disk).
