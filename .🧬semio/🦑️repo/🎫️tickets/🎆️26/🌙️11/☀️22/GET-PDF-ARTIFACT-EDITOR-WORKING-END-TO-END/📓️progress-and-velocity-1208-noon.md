# 📈 Progress, Outlook and Velocity — 2026-12-08 12:30

This continues `📓️progress-and-velocity-1208.md` (03:00).

## Status

The PDF-side fixes from r77 are all in the source and verified natively.

| Item | Result | Note |
|---|---|---|
| Canvas page memo (removes the 3 s/page full-scene repaint) | Window tests 11/11, wasm check clean | `📓️thesis-open-performance.md` |
| Guest clock stride (`InstantDeadline`) | 7 + 4 tests green | `📓️guest-clock-reads.md` |
| Page-editor suite | 85/85 green; one stale count test updated (layout now has 6 windows) | `📓️thesis-open-performance.md` |
| Thesis-open drain livelock, footer-covered rows, clipboard harness drift, trace measure leak, closure loader std-env and sealing hole | Fixed earlier | `📓️progress-and-velocity-1208.md` |

**No end-to-end green yet.** The connected (multi-user) proof and then the full acceptance run (gates and e2e, en and de, oracles) are still pending. The acceptance run rebuilds the browser wasm with every fix.

## Blockers since 03:00 (mostly infrastructure from concurrent agents), and what was done

| Time | Blocker | Action | Note |
|---|---|---|---|
| 03:00 | Two test runs starved 2.5 h asking 6 GB beside a 3.8 GB tenant | Requeued at 3 GB (my sizing mistake) | — |
| 05:59 | `repo cargo` refused everywhere: "Cargo runs only through the native repo binary". The installed launcher was a stale Go symlink. | Seed installer, then `repo-mcp:install`. The native 220 MB binary is now live. | `📓️repo-cargo-native-only.md` |
| ~06:00 | Actor-host test target did not compile (peer API drift) | Ported 3 test files. Root-caused a real receiver under-report: the macOS pthread `Mutex` lazily allocates a 64 B box. Replaced it with a private `Lock<T>`, then hardened it (guard Send/Sync, bounded spin then yield). | `📓️guest-clock-reads.md` |
| 08:10 | **Mass deletion**: about 74,800 tracked files gone from the shared tree, including the whole PDF editor (3,495 files) | Replica supervisor restored most of them. The rest (897 files) were written back from HEAD or from the 23:48 source cut, without overwriting newer live edits. Classification found 0 lost session edits. | `📓️mass-deletion-recovery.md` |
| 08:xx | Root `package.json`, `bun.lock`, `bunfig.toml` missing | `package.json` came back via a peer; the other two were written from HEAD (they are authored root contracts). | `📓️connected-r78.md` |
| 09:40 | Scope lock files stale after the restructure | `repo dependencies lock --scope` for 4 scopes | `📓️connected-r78.md` |
| 10:20 | Native MCP release build failed in `semio-os-mcp-plugin-runtime`: `serde_json` unresolved (11 errors) and E0499 double `&mut` | Imported via the `semio_framework_value::serde_json` re-export, per the library-behind-interface rule. Split the effect loop: note effects first, then admit reply frames. | — |
| 10:00–11:30 | Every `repo run` restarted 6× (`StaleImplementationErrorV1`), then the styling-tokens producer exited 75. Cause: the live repo-tooling sources were being edited, and the seal had not been promoted since 00:17. | Ran `SEMIO_REPO_SEAL=promote` once on a no-op command. 10 implementation snapshots were promoted green (3ad4eeb49f87). | — |
| ~10:00 | 62 editors registered `snapshot-source` twice; 4 Space crates were missing the `semio-framework-value` dependency | Fixed (by the connected agent) | `📓️connected-r78.md` |

## In flight (12:30)

1. **Connected proof**, run r78 on a fresh source cut with the MCP fix: native MCP and Hub release build, 2 h in, holding about 4.7–6.6 GB. When it is green, the same agent runs the full acceptance with `PDF_ACCEPTANCE_CONNECTED_REPORT`.
2. **Actor-host lib tests** (target 38/38), then a page-editor rerun. They are queued for 3 GB behind the connected build.

## Expected finish

- Connected build and run: about 1–2 h.
- Full acceptance after that: about 3–4 h (wasm rebuild about 1.5–2.5 h, then the sweeps).
- **First all-green attempt: about 17:00–19:00 today.** That assumes no further tree-wide breakage by peers; each event like this morning's has cost 2–4 h. A product failure that needs a wasm change adds about 2–3 h.

## What I anticipate

- The thesis save/reopen deadline (r77) should be cured by the canvas memo, but this is unproven.
- The gates stage was not run in r77 and may surface new failures.
- More peer churn is likely: tree-wide moves, tooling edits that trigger restart storms, and compile drift in shared crates.

## Resources

- **Memory is the binding constraint.** 16 GB, with a 3.3 GB floor. The connected build alone holds 4.7–6.6 GB. The CPU load of about 5 on 10 cores means CPU is about half used.
- Agents: 2 executors are active (connected/acceptance on Sonnet, the test runner on Haiku). More agents would only queue on memory, since every remaining step is a cargo, wasm or browser job.
- Waste today came from coordination and infrastructure, not from a lack of parallelism:
  - 2.5 h of starvation from oversized requests;
  - about 2 h lost to the mass deletion;
  - about 1.5 h of restart storms;
  - about 1 h for the stale launcher.

## Clean long-term velocity improvements (new since 03:00; the earlier list still stands)

1. **Protect the shared tree against mass deletion.**
   - The replica daemon should refuse to propagate a delete burst above a threshold (for example more than 500 tracked files per minute) without an explicit, ticketed restructure intent.
   - Keep a rolling content-addressed shadow of the live tree, including uncommitted edits, every few minutes. Recovery is then one verb (`repo tree recover --since 08:00`) instead of a forensic three-way diff.
2. **Commands read the sealed implementation, never the live one.** Projection and planning sources (the `.mjs` and `.ts` of `📚️library`) should come from the sealed snapshot. Live edits by a tooling agent must not restart every other agent's command. Promotion should be continuous and automatic: a verified candidate is promoted on a timer, not only by a landing. Today the seal sat 10 h stale and blocked producers with exit 75.
3. **Self-healing launcher.** The bootstrap should detect a stale or foreign launcher at the public entry and replace it with the verified seed (zero-touch). A missing native verb should never surface as a refusal to the caller.
4. **Restructure as an atomic, verified transaction.** A tree-wide move (plugins into a new taxonomy, manifests, scope locks, root manifests) should land as one transaction: apply into a staging copy, regenerate locks, run `cargo check` and the descriptor probes, then swap. That rules out the half-moved state that cost hours today: missing root manifests, stale locks, dangling path dependencies.
5. **Compile-health gate on shared crates.** Run a cheap continuous `cargo check --workspace --tests` on idle fleet machines and attribute the first breaking edit to its ticket. Today `semio-os-mcp-plugin-runtime` stayed broken for about 6 h, and actor-host tests for days, before a consumer hit them.
6. **Narrow builds for proofs.** The connected proof builds the entire native Hub (3,000+ crates, about 4.4 h cold) to exercise one plugin. A per-plugin hub composition (only the PDF extension plus the framework) would cut that to minutes. This is the same idea as the sharded wasm build in the earlier list.
7. **Capacity-aware agents by construction.**
   - `repo capacity` should size requests from history, which it already does for runs, and do the same for `command`.
   - It should reject never-fitting requests immediately.
   - It should expose `repo capacity advise`, so agents never hand-pick `--memory`.
8. **Per-agent evidence folders.** Use `🗑️generated/<agent-run>/` so cleanup can never wipe a peer's evidence. This happened once today and cost a rebuild.

## Update 16:50

- Actor-host `--lib`: **38/38 green**. It was blocked by six failed attempts; the last one failed because the installed `repo` was older than the checkout's Cargo contract. Fixed with `repo run repo-mcp:install`.
- Page-editor tests: **85/85 green**. The crate belongs to the nested PDF workspace, so it has to be run with `--manifest-path` (`-p` from the root workspace finds nothing).
- Connected r78: the Hub build has finished (`synchronize` complete, 6.3 h). The run has moved on to its later stages.
- ETA: the multi-user run took about 4 h longer than planned. A first all-green attempt is now expected late evening.
