# 📊️ Progress and Development-Speed Report (2026-12-09)

## 1. Progress

| Area | State |
|---|---|
| Compilation (`check --tests`) of all 16 norm workspaces plus the norm root | ✓ passed (before today's last UI edits) |
| `LiveRequest` argument rollout (viewport/report APIs, 6 norms) | ✓ done, compiled |
| `JsonWriteNode::Octets` arms (3 framework/stdio crates) | ✓ done, compiled |
| Editor test window roster (`headless_view`, 15 norms) | ✓ done; EN 1990 verified 47/47 + 42/42 |
| Viewer UI arena registration (`FixtureUiArena::admit`, 13 norms) | ✓ done; EN 1990 verified 14/14 |
| EN 1997 editor test failures (manifest, settle race, glyph) | ⚠ fixed in code, not yet re-run |
| Stale manifest counts EN 1991, EN 1998, DIN 16798 | ⚠ fixed in code, not yet re-run |
| Handcrafted-UI audits parts 1–3 (all 16 norms) | ✓ done, false claims corrected |
| ISO 16757 diagrams window (editor + viewer) and full geometry window | ⚠ written, not compiled |
| Handcrafted defect fixes (EN 1999 drawing frame, EN 1997 footing/kern/load cases/GEO-3/decimal comma, DIN 18599 peak month + zone-name fallback, ISO/EN 1998/DIN 4108/DIN 16798 untranslated tokens and German wording) | ⚠ written, statically checked, not compiled |
| Stale EN 1993 doc comments in EN 1992, 1994, 1999, DIN 16798 | ✓ done |
| Full test sweep over all workspaces (`test-all-22`) | ✗ blocked by host (see §3) |
| E2E rerun (`e2e-rerun.sh`) | ✗ blocked by host |

## 2. Expected finish

Code work is essentially complete; what remains is verification. Once the host has ≥ 9 GiB free disk, the queued watcher starts the serial sweep automatically. A serial sweep of 17 workspaces at `--parallelism=2` takes roughly 2–4 h on this 16 GB machine, plus one fix-and-rerun round for whatever fails among the unverified edits (expected: a handful of type errors in the ISO 16757 geometry window and maybe the token-word helpers). Estimate: **finished about 4–6 h after the disk is freed**. Without intervention the host will not recover on its own: free disk fell from 6 GiB to 3 GiB during the last hour while swap grew to 18 GB.

## 3. Problems faced and fixes

| Problem | Fix |
|---|---|
| API change: `LiveRequest` missing in viewport tests (E0061) | Added `live()` helper per test module |
| New `JsonWriteNode::Octets` variant not covered (E0004) | Added encode / refusal arms |
| Editor tests: window absent from ViewModel roster | Shared `headless_view(window_kind_id)` helper in app-surface |
| Viewer tests: UI arena without lifetime registration | `FixtureUiArena::admit()` in every viewer handcrafted test |
| Live evaluation paint waits only 16 ms → flaky checks | `render_settled` in EN 1997 test context |
| Two sweeps sharing one attempt file | Per-PID attempt file |
| Memory warden killing cargo (exit 143/137), ENOSPC | Capped to ≤ 2 concurrent builds, serial sweep, `repo cache gc --reclaim` between workspaces |
| Haiku audits with false claims (EN 1990/1991 "not handcrafted", EN 1999/1998 layout, G5/G6) | Every claim verified against files before acting; corrections appended |
| Stray agent `find /` shell | Stopped |
| **Unresolved:** macOS `fseventsd` (pid 85913) leaks to 15 GB RSS → ~17 GB swap files on the system volume → 3 GiB free disk | Needs `sudo killall fseventsd` (no sudo available to agents) |
| **Unresolved:** rust cache image `fixed.dmg` keeps ~52 GB host blocks while ~15–20 GB is used inside; `repo cache gc --idle` reports `reclaim-failed` | Needs a framework fix (§5.1) |
| Fleet: `repo test-file --remote-only` returns `no-idle-machine` | Fell back to native tools |
| `semio` MCP server disconnected in this session | Used `repo` CLI instead |

## 4. Anticipated issues

- Compile errors in the statically written ISO 16757 geometry window (`IdMap::iter` item types, `impl Trait` lifetimes, panel closure patterns).
- The checks-after-open timing race fixed in EN 1997 likely exists in other norms' editor tests; the fix pattern (`render_settled`) is ready.
- Other agents keep changing framework APIs concurrently (as with `Octets`, `LiveRequest`), so further mid-sweep breaks are likely.
- Inconsistent handcrafted folder styles (inline + `📐️drawings`, concept folders, EN 1992 `🖐️signature`) are a follow-up refactor, not a defect.

## 5. Resource use

Not saturated, and deliberately so. CPU is idle because every build is gated on the disk floor; running more would only produce warden kills and ENOSPC, which already cost hours earlier. Agents were used throughout (Sonnet for fixes, Haiku for read-only audits), and while builds were blocked all remaining static work (audits, defect fixes, docs) was done. The fleet had no idle worker. The real bottleneck is one leaking system daemon plus an image that does not return blocks, both outside agent reach.

## 6. Clean long-term solutions for faster development

### 6.1 Build infrastructure

1. **Cache images below the macOS block-return limit.** Split the rust image into several images of ≤ 32 GB each, or use APFS sparse bundles with band compaction, so `repo cache gc` actually returns blocks while compilers run. Today one oversized `fixed.dmg` holds ~35 GB of dead blocks hostage.
2. **Memory-aware admission includes swap and disk.** The capacity gate should account for swap files consuming the data volume and refuse early with a clear reason, instead of letting the memory warden kill builds mid-way.
3. **Doctor check for leaking system daemons.** `repo doctor` should detect `fseventsd` (or `mds`) above a threshold and print the one-line fix, and the replica daemon should exclude `target/`, cache images and `🗑️generated` from FSEvents-watched trees (or watch fewer, coarser roots), since the replicated worktree with millions of build files is the likely leak driver.
4. **Fleet as the default for heavy tests.** Route `cargo test` of norm workspaces to remote workers by default, with local fallback, so a 16 GB laptop is only an editor. Fix the `no-idle-machine` case by queueing instead of refusing.
5. **One workspace for all norms.** Seventeen separate Cargo workspaces rebuild the shared framework 17 times in separate lanes. A single workspace (or one shared `target` lane per configuration) would cut sweep time and disk by most of that factor.

### 6.2 Framework and API evolution

6. **Atomic API changes.** When a framework type changes (`LiveRequest`, `Octets`, window roster, UI arena), the same change should update all callers in one step, enforced by `repo affected` + `check` of every dependant before the change counts as landed. Most of today's work was repairing downstream fallout of other agents' API changes.
7. **Shared norm test kit.** `live()`, `headless_view`, `FixtureUiArena::admit`, `render_settled` and the manifest checks are copied into ~30 test modules. One `norm-test-kit` crate in the norm registry would make such changes a one-file edit.
8. **Derive instead of assert counts.** Manifest tests assert hand-written window/mode counts that go stale on every new window. Assert against the declared definitions instead.
9. **Deterministic live evaluation in tests.** Give tests a synchronous evaluation mode, removing the 16 ms paint race entirely rather than settling in each test.

### 6.3 Norm UI consistency

10. **Schema for handcrafted windows.** One layout convention for handcrafted windows (one folder per window with its own unit test), checked by a lint, so audits are mechanical.
11. **Lints for i18n and accessibility.** Mechanical checks for single-language strings, `locale == De` branches instead of `chrome`, numbers formatted without locale, raw enum tokens in UI text, and status without glyph plus word. These were all found by manual audits today.
12. **Shared vocabulary per norm.** A schema-first `Term` table per norm for enum tokens (medium, port type, role, orientation), so windows cannot show raw tokens.

### 6.4 Agent workflow

13. **Verified audits only.** Read-only audit agents produce claims that must be cross-checked; about a third of today's Haiku claims were wrong. Audits should cite the exact grep or read that supports each claim, and audit tooling should list all window roots (including `✳️any/🖐️handcrafted/`).
14. **Compile-on-write for agents.** A cheap incremental `check` of a single crate (shared warm lane) should be available even under pressure, so agents never have to write code they cannot compile.
