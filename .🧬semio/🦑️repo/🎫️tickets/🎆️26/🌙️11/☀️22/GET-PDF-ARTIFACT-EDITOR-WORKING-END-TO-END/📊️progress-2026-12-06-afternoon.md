# PDF editor: progress and development speed (2026-12-06, 16:00)

This note follows [📊️progress-2026-12-06.md](📊️progress-2026-12-06.md).

## Where it stands

| Stage | Result |
|---|---|
| Native gates | Green as of r39. |
| Command-ingress livelock (the cause of about 180 of the 187 browser failures in r45) | **Fixed and verified natively**: 104 sequential commands, plus the refusal → edit rounds and the quiet-turn fixture law. |
| Conflict history edits (factory abandon) | **Fixed.** All 16 history-edit tests pass, both plain and conflict variants. |
| Wasm plugin build with both fixes | **Not built yet.** Runs r46 to r61 each stopped in the plugin build, never in PDF code. r62 is building now. |
| Browser matrix | Last result is r45: 611 pass, 187 fail. It is waiting on r62. |
| Connected release | The inputs are audited ([📓️connected-release-prep-1206.md](📓️connected-release-prep-1206.md)). The proof and activation must be regenerated after a green matrix. |

## Expected finish

| Step | Duration |
|---|---|
| r62 plugin build | ~1.5–2.5 h, if the shared tree holds still |
| Browser matrix | ~3 h |
| Triage of remaining real UI failures and a rerun | ~3–5 h |
| Connected release | ~2–3 h |

- Realistic total: **10–14 h**.
- The dominant risk is not PDF code. It is how often the shared tree breaks the 1.5–2.5 h build (about one break per hour today).

## Problems faced since the morning note, and fixes

Every row below blocked the plugin build. None of them was in PDF code.

| Problem | Fix |
|---|---|
| Half-landed peer edits: the schema-document-index shard move, the kernel label count, the xlsx worksheet-pin (`action_refs`, a 4-arg call), `follow_writer_waits`, a wrong `workspace` path depth in the new agent-clients Cargo.toml, missing store-gate imports | The peer fixed it, or I made the smallest correct repair |
| `--source=snapshot` refused the build ("exact managed workspace Source binding required") | Outdated installed launchers, CLI and service; both were rebuilt from the tree ([📓️snapshot-source-binding.md](📓️snapshot-source-binding.md)) |
| The snapshot run polluted the JS dependency generations with links into `~/.l/3f08/s/repo-6`, and the live tree adopted them. The result was mixed module copies and "resource control issuance required". | 1,821 links repaired in place, the resident services restarted, the issuance tables shared across module copies ([📓️resource-control-issuance.md](📓️resource-control-issuance.md)), generations keyed by root ([📓️dependency-generation-root-links.md](📓️dependency-generation-root-links.md)) |
| `repo cargo` was refused with "sealed partition reader unavailable" | Inherited pin variables are now stripped for promotion children ([📓️sealed-partition-reader.md](📓️sealed-partition-reader.md)) |
| "Closed captured runtime entry command required" | The loader grew to 35,297 bytes and hit a stale 32,768 transport cap. The cap is aligned to 65,536, and the refusal now names the violated path ([📓️captured-runtime-entry.md](📓️captured-runtime-entry.md)) |
| "Uncaptured implementation require refused" | The sealed tool snapshot was stale. It was re-promoted ([📓️uncaptured-require.md](📓️uncaptured-require.md)) |
| Authorizer bundle restart after a successful 83-minute build | A design and patch are ready ([📓️authorizer-snapshot-restart.md](📓️authorizer-snapshot-restart.md)). They are not applied yet, because applying them restarts running builds. |

Housekeeping:

- About 1.4 GB of stale ticket output was removed.
- Duplicate watchers and stale verification builds were stopped. One of them cancelled r57 by colliding on the same Nx tasks.

## What I anticipate

- **More shared-tree breaks during r62.** I will keep repairing them minimally and relaunching. Each one costs 2 minutes to 2 hours, depending on when it hits.
- **Real UI failures in the browser matrix once the livelock cascade is gone.** Likely areas: Details attribution, props-de insert latency, protected documents, parser fixtures, and bilingual refusals.
- **A connected release that needs a fresh proof, activation and source cut.** The r35 command line has path bugs, which are documented.

## Resource use

- **Memory is the binding constraint**, not CPU.
  - The host has 16 GB, and swap is at 6.8–8.1 of 8–9 GB.
  - One plugin build takes 5–7 GB. The graph service takes 3–7 GB. Other agents' builds also run here.
  - Two heavy jobs at once push the host into swap and cause warden cancellations, and those cost more time than they save. So the plugin build runs alone.
- **Agents.** Sonnet agents fix independent tooling and framework defects in parallel (8 today). Haiku agents run read-only audits. Agent verifications are limited to small targets so they do not compete with the plugin build.
- **Fleet offload.** Still unavailable, so the work falls back to native tools.
- **Disk.** 19 GiB free.

## Clean long-term development-speed improvements

Ordered by today's measured cost.

1. **Atomic landings by default.** A file set that does not type-check or compile must not become visible in the shared tree. Today about 8 half-landed edits each cost a build.
   - `repo land` exists. Make it the only way agents publish multi-file changes.
   - The replica daemon could hold back a landing group until its files are consistent.
2. **Pinned, immutable execution that actually works.**
   - A long build must run on one source snapshot and one sealed tool snapshot, end to end.
   - Snapshot mode must never write back into live shared state. Today it polluted the dependency store and the launchers.
   - It needs conformance laws: a snapshot run leaves the live `.cache/b/d` and `node_modules` byte-identical.
3. **Self-updating, versioned launchers.** The CLI and service launchers silently stayed on Nov 29/30 builds while the tree moved on.
   - The launcher should check its own digest against the tree and rebuild or refuse with a named remedy.
4. **Refusals that name their cause.** "Closed … required" messages cost 20–60 minutes of investigation each.
   - Make every schema refusal include the violated path, en/de, enforced by a law.
5. **A pre-flight compile gate for big targets.** Before a 2-hour build:
   - type-check the tool closure (seconds);
   - `cargo check` the component's crate graph (about 10 minutes).
   - Break early, with the file and its writer named.
6. **A fast native law per browser-observable behavior.** The bounded-turn command law found the livelock natively in minutes. Make it a generic plugin law for every plugin.
7. **Incremental wasm builds with a working shared unit cache.** Today most units compile cold. With the cache, a rebuild after a one-line framework change would take minutes, not 1.5–2.5 h.
8. **One capacity broker per host that agents query before starting heavy work.** It should answer with a queue position, not oversubscribe and let the warden kill jobs.
