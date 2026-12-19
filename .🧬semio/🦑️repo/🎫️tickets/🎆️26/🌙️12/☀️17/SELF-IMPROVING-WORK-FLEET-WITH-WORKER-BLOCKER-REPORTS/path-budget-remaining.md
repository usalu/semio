# Path Budget: the Two Remaining Failures (g1-server-915, g1-server-916)

## 1. Source paths below the tickets folder (g1-server-915)

Cause: 107 files were mirrored source copies, forbidden by CLAUDE.md (trees under `ready/`, `landing/`, `tree/`, `merged/`, `cas-store/set/`, `.patch` and `.diff` copies of tracked files), plus a stray percent-encoded `.%F0%9F%A7%ACsemio/...` tree of four generated outputs (a tool that spelled a ticket path as a URL).

Done:
- Deleted the 107 copies (all reproducible from the tree or from the replica store) and the stray tree; emptied folders removed. Markdown reports, scripts and short fixtures next to them stay.
- Ticket slug bound at creation: tickets schema `TicketPathPolicy` (`maximumSlugCharacters` 80, UTF-16 code units of the whole slug, parent chain included; `TicketId.slug.maxLength` 80) with the English and German refusal text. The folder prefix `.🧬semio/🦑️repo/🎫️tickets/🎆️YY/🌙️MM/☀️DD/` takes 45, the longest canonical root 39 plus separator, so 90 remain for the files below.
- Enforced in both implementations: Rust `ensure_ticket_slug_bound` (`🪪️ids`, called by `ticket_slug_from_title`, `open` with parent, title change with parent) and Go `EnsureTicketSlugBound` (`🏛️core`, called by `TicketSlugFromTitle`, `CreateTicket`, `UpdateTicketTitle`, `service-close` title change). Cross-language vector: `🪪️id-vectors.json` gained a title and an emoji/title pair of 90+ slug characters (both languages project `refused:invalid`); Rust unit test asserts the schema constant, the boundary and both texts.
- The budget test itself keeps guarding every tracked or trackable file below the longest canonical root.

Not done: no tool that writes plan or draft files into a ticket folder checks its file name length (`<name>_<id>.plan.md` is short in practice); the budget test is the net.

## 2. Sealed code snapshot (g1-server-916)

Cause: `.cache/f/code/<64 hex digest>/files/<repository path>` put 85 characters in front of every mirrored source path (deepest mirrored path 181 characters, 306 below the macOS root).

Decision: a short in-checkout layout, not the home short root. A home placement still would not fit (31 + `/k/` + digest + `/files/` + 181 stays above 216 with any full digest) and would need the 4-hex checkout hash computed by three standalone files (supervisor, boot entry, Rust) that import nothing. The local directory is now named by the first 12 hex characters of the digest; the full digest stays in `sealed.json` and is what every reader compares. The store keeps the full digest.

New layout: `<worktree>/.cache/f/k/<12 hex>/{sealed.json,files/}`, prefix 30 characters (deepest mirror 211 of the 216 allowed below the longest canonical root).
- Schema: resilience `CodeSnapshotLayoutPolicy` (`directory`, `keyCharacters` 12, `prefixCharacters` 30, `obsoleteDirectories` `.cache/f/code`).
- Readers and writers: `codeDirectoryV1`, `codeSnapshotKeyV1`, `codeSnapshotDirectoryV1` (resilience; used by seal, list, prune, publish, newer-code, operations, provision, sealed-fallback via `listCodeSnapshotsV1`), the standalone supervisor (`snapshotDirectory`, `snapshotsOf`, `install`, sealed-run), the boot entry `.mjs` (`snapshotsOf` accepts a 12-hex local or 64-hex entry/store name and reads the digest from the seal), Rust `code_directory`, `code_key_characters`, `code_snapshot_directory` (read from the schema), `code::list`, `seal`, `publish`, the daemon `supervise`. Trampoline and ready-role fallback need no change of their own: they read through `listCodeSnapshotsV1`.
- Reclaim: new disk-recovery writer `obsolete-code-snapshots` (priority 81, `age-prune`, root `{workspace}/.cache/f/code`, bound `obsoleteCodeSnapshots` 1 hour, keep none) run by `repo cache gc`; a test ties its root to `obsoleteDirectories`. The 5 old snapshots on this machine were removed by hand.
- Tests: resilience layout test (schema vs library vs supervisor vs entry vs Rust source, prefix length equals the declared one), Rust layout test, disk-recovery writer test; existing tests moved to the new layout.

## Verification
- Budget test: 5 of 6 pass (source paths now pass; the generated-tree test got a 600 s timeout, its walk of `.cache` takes 100 to 165 s). The sealed snapshot no longer shows up. The one remaining generated-tree offender is not the snapshot: live or dead cargo temporaries `.cache/b/r/m/u/l/p*/debug/build/<crate>/<hash>/out/*.rcgu.o.<pid>-<hash>.cargo-name.tmp` (271 to 291 characters) of the in-checkout fallback cargo lane, used while the case-sensitive compiler partition is unavailable on this host (blocker g1-server-922, cargo area of other agents). It passes once those builds finish and their leftovers are reaped.
- Passing: resilience 31, replica resilience 28, sealed-fallback 8, disk-recovery 33, newer-code 14, snapshot-upgrade 6, boot 26, green-store 2, sealed-run 1, directed 4.
- Failing and not caused here: provision tests (4: the real module now imports the boot entry `.mjs` from `🔁️replica/🟦️.ts`, the kit fixture loses the watchdog script, a 60 s store timeout), entry tests (3, watchdog and adopt-store), boot-async (read count 41 against 40, another agent edit of the supervisor).
- Rust: `repo test-rust semio-framework-replica-supervisor` could not start (capacity ledger wait, then "Cargo could not describe the workspace test targets"); the Rust edits are reviewed, not compiled.
