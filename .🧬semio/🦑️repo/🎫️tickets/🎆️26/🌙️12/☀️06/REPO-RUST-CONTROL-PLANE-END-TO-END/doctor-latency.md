# Doctor latency and the uniform `--language` flag

## Problem 1: `repo doctor` latency

### Findings (sub-phase profile, `SEMIO_REPO_PROFILE=1`, spans `doctor.probe` per area and `doctor.tool` per spawned tool)
Before: wall 6.6 s. Per probe: replica 6415 ms (timeout), tools 1279 ms, graph 548 ms, processes 149 ms, the rest under 150 ms.

Root causes
1. replica: the compact fleet-status runtime schema subset (`fleet-status/🧬️schema/🗜️runtime/🔣️.json`) lacked `NativeBacklogReadPolicy` and `NativeReplicaTailPolicy`, so the backlog reader threads panicked ("native backlog limit"); the collector then waited on a channel that never completed until the 5 s probe deadline. Fixed by adding both definitions to the subset (generator list in `🗜️runtime/🟦️.ts`), and the collector now treats a disconnected reader channel as a failure instead of waiting.
2. tools: ~16 version subprocesses per run. Now a stat-validated memory (`.cache/f/doctor-tools.json`: canonical program + script file size/mtime, probe arguments, rust-toolchain files, max age `toolMemoryMilliseconds` = 1 h) spawns nothing for an unchanged tool. 1279 ms -> ~20 ms warm.
3. phases: only `leases` and `capacity` (the pid suppliers of `processes`) run first; everything else, including `processes` and the slow `replica`, runs together in the second batch (replica queued first).
4. replica journal: the shared reader now keeps a local stat-validated read model (`.cache/f/replica-segments.json`: per segment size, mtime, complete-line offset, events). Unchanged segments are not read, appended segments are tailed from the stored offset, a vanished segment is compacted (skipped, not an error; the gap reader keeps treating it as unavailable). Reader parallelism 4 -> 16 (NFS store, about 20 ms per directory operation). Doctor retries once when a segment vanishes mid-read.

### Result (warm, loaded machine, load average ~13)
- All checks except replica: **0.21-0.26 s** wall (profile: `profile-without-replica` evidence below: tools 17 ms, storage 84, graph 75, processes 132, caches 45, capacity 41, leases 11).
- Full doctor: 1.7-4 s on this machine. The replica probe alone is 0.5-2 s: the group store is an NFS share (`/Volumes/semio-store`), and the remaining cost is the per-origin attestation reads, the heads listing and the activity collector's directory listing over NFS, which the tail read model does not cover. **The under-1 s target is met for everything local, not for replica on a loaded NFS machine.** Next step if needed: extend the model to the attestation and activity listings.

Profile evidence (without replica):
```
capacity 40.7 ms, leases 11.0, tools 16.8, sessions 0.4, storage 84.3, graph 75.0, dependencies 24.3, processes 132.0, caches 44.7
```

### Tests
- `native::backlog::model_tests::a_run_reads_only_what_changed_and_a_vanished_segment_is_compacted` (fixture journal: first run reads all bytes, unchanged run reads 0, append reads only the new line, vanished segment skipped and forgotten).
- Doctor, fleet-status, command-framework, language and repo-cli lib suites pass (171 + others).

## Replica: local status record (final step)

The replica daemon (TypeScript, `🤝️shared-worktree/🔁️replica`) writes only `health.json`, `cursor.json` (its own cursors), `converge.json` and `daemon.lock` locally; it publishes no backlog status, and the lag of the other replicas is derived from their attestations in the NFS store. So the record is defined schema-first and written by the reader that has to walk the store:

- Schema `ReplicaStatusRecord` in `🚢️fleet-status/🧬️schema/🔣️.json` (`version`, `source` daemon|reader, `origin`, `wallMs` freshness stamp, `reason` fresh|missing|stale|damaged, `backlog` facts), policy `statusFreshMilliseconds` = 60000, `maximumStatusBytes`. File `.cache/f/replica-status.json`, written atomically.
- `replica::read` (shared by `repo doctor` and `repo fleet status`) first loads the record (validated against the schema); a fresh one serves the facts with no network access. A missing, stale or damaged record sends it to the store (with the segment, attestation and heads read model) and it publishes the new record with the reason.
- Doctor reports it: finding `replica.status` (info, en/de, rule in `📖️rules/🔣️.json`, fact `replica.status.reason`), so the fallback is never silent. A daemon that publishes the same record (`source: daemon`) makes the finding disappear; **the TypeScript daemon was not changed**: `bun` is not installed here and the daemon of this machine is blocked on a full disk, so a change could not be run. This is the one open item.
- The read model also covers attestations (stat-validated per `attest.json`, no re-read or schema validation of an unchanged file) and the heads listing (validated by the directory mtime).

Result: warm full `repo doctor` **0.17-0.24 s** (record fresh); a run that has to refresh a stale record walks the NFS store: 2-5 s on this machine at load average ~13 (the three NFS round trips of attestations, heads and the activity collector are still per run on a refresh). `repo fleet status` reads the same record.

Tests: `status::tests::a_record_serves_while_fresh_and_falls_back_when_missing_stale_or_damaged` (missing, fresh, stale, damaged), the segment-model test extended with the stored attestation/heads facts (stat-validated, survives a restart), and a doctor fixture case with its oracle entry for `replica.status` (the oracle entry was generated with the Rust core; the TypeScript oracle generator has no `replica.status` yet). `raw_help` now reads the language the shared parser consumed (`explicit_language`) instead of re-parsing `--language`.
Additional changed files: `🌊️backlog/📋️status/🦀️.rs` and `🧪️tests/📋️status/🦀️.rs` (new), `🌊️backlog/🦀️.rs`, `🧭️segment-model/🦀️.rs`, `⌛️lag/🦀️.rs`, `fleet-status/🧬️schema/🔣️.json` and `🗜️runtime`, doctor `🔎️probes/🌊️replica/🦀️.rs`, `🧮️analysis/🦀️.rs`, `📖️rules/🔣️.json`, `🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/🔣️.json` and `📄️oracle.json`, and `⌨️cli/🧭️repo-cli/📖️help/🦀️.rs` (`raw_help`).

## Problem 2: `--language` everywhere

Decision (coordinator): one canonical spelling, `--language=en|de` (also `--language en|de`); no alias. `--lang` is gone everywhere (315 files outside tickets: protocol JSON and schema, verb parsers in Rust and TS, help and text catalogues, fixtures, tests, command-tree flag name `language`, framework `explicit_language`). Help snapshot column padding adjusted in `⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json`.
Raw-argument verbs (`os`, `cargo`, `exec`, ...) skipped the shared flag parsing; `parse` in the command framework now consumes `--language` for them too (before `--`).
Test: `every_verb_accepts_the_language_flag_in_both_languages` with fixture `🧫️fixtures/🚪️entrypoint/language-flag.json` (every verb, `en` and `de`, trailing and leading position, `--lang` refused, real command-tree parse).
Smoke with the built binary over goal, session, leases, ticket, todo, interaction, doctor, fleet, claim, capacity, show, graph, commit, clean, agents, os, format, lint, schema, release, components: all accept `--language=en|de`; `repo --language=de format --help`, `repo os --language=de` and `repo doctor --language=de` answer in German.

## Changed files (paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/` unless absolute)
- 📚️library/🏗️build/🩺️doctor/⌨️command/🦀️.rs (profile spans)
- 📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs (tool memory, phases, replica retry)
- 📚️library/🏗️build/🩺️doctor/🔣️policy.json, 🧬️schema/🔣️.json, 🟦️.ts (`toolMemoryMilliseconds`)
- 📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json (parallelism, `maximumModelBytes`), 🗜️runtime/🔣️.json and 🟦️.ts
- 📚️library/🏗️build/🚢️fleet-status/📥️readers/🌊️backlog/🦀️.rs (disconnect handling, model binding)
- 🤝️shared-worktree/🔁️replica/🌊️backlog/🦀️.rs, 📜️tail/🦀️.rs, new 🧭️segment-model/🦀️.rs, new 🧪️tests/🧭️segment-model/🦀️.rs
- ⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs (test), ⌨️cli/🧫️fixtures/🚪️entrypoint/language-flag.json (new)
- ⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs, 🎮️command-framework/🦀️.rs (flag name, raw verbs)
- 📚️library/🏗️build/🦀️test-rust/⌨️command/🦀️.rs (duplicate arms)
- 📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json (padding)
- 🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔣️.json and 🧬️schema/🔣️.json (flag `--language`)
- the `--lang` -> `--language` rename touched 315 further files (rs, ts, json, md, py, go, feature) outside the tickets folder; the list is the set of files that contained `--lang` at the start.
