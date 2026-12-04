# XLSX Progress and Development Speed

## Progress and finish estimate

The latest sealed native run, `f66daa8843b9`, compiled and ran six central XLSX cases. All six failed. Four stopped during preflight with the same original Work reservation error. The empty diff reached commit and exposed a Post identity mismatch. Structural replacement was rejected by the classifier in that sealed source; a subsequent classifier change passed focused checks and still needs the coordinated native run.

Focused tests cover direct Number, Boolean, and Empty replacements, removal of an implicit cell successor, reinsertion that restores the successor's implicit reference, typed inversion, and prepublication cancellation. OpenPyXL checked 14 workbooks. The live ElementTree check passed all 10 structural replacement cases. The Expat oracle was missing the three newer fixture branches. I extended it and verified all seven central fixture XML shapes and logical cell values, including the distinction between Boolean and numeric values. These oracles check the fixture and edit shape. Native execution is tracked separately. The retained-insert and vocabulary packages are back within their enforced limits.

The next checkpoint is a sealed central run with seven cases after the Post custody repair and native scheduling correction are ready. The last warm build took roughly 12–15 minutes. A useful planning range for the next gate is 15–30 minutes after sealing, subject to changed dependencies and local contention. The central result will determine the remaining scope. Mounted Store and workbook round-trip verification still follow. There is no reliable completion time yet for the XLSX goal or the broader repository goal.

## Problems fixed and remaining

- The native fixture originally provided one retained copied item per action in phases requiring more. It now supplies a bounded test grant and explicitly retrieves completed producers.
- The same-index classifier now accepts the authenticated remove/add pair as one edit. The latest sealed test predates this fix.
- Reinsertion now uses a single sparse diff for the cell insertion and removal of the generated successor reference. Focused checks validate normal and cancellation paths.
- The empty-diff failure traced to comparing a projected address across a move from Source to Unique custody. The Post repair now carries an authenticated original-source handback through Store commit and recovery. The shaped central check passed moved-payload, missing-witness, and foreign-witness cases. A focused native projection witness run is underway.
- Production Store and the integration fixture both invoke worksheet preflight inside an active original Work reservation. Worksheet metadata then tries to open another action through that same single-action control. The scheduling correction needs to finish the outer receipt before the child opens its original action, keep pending child state recoverable, and account for child work once. The existing failure is a shared framework integration issue.
- A bootstrap import blocked local launches earlier and was repaired. A previous fleet queue timed out. The last central gate used the native fallback.

## Agents and machine resources

All four agent slots were used for this phase, including coordination. The independent contract audit traced the accounting and returned. Another agent is reproducing the Work failure, and the Post repair is in a focused native build. The current bottleneck is the ownership dependency between child preflight phases and central scheduling. The host reports 10 logical CPUs, 16 GiB RAM, 37 GiB free disk, and a sampled one-minute load average of 3.27. That sample does not indicate CPU saturation. The sealed run found 506 local build-unit hits out of 695 and compiled the other 189 locally. No units were fetched from or offloaded to the fleet. Launching another large build before related source edits land would spend cache and memory on an obsolete seal. A separate build already has a retained-insert gate in progress.

## Long-term development speed

1. **Fast native contract lanes.** Build a small target against the real Work, Post, and Store owners and cover denied grants, pending receipts, Source handback, and cancellation. Run it before the XLSX-wide gate. The earlier central run had 695 build units to expose errors in these links.
2. **Targeted immutable inputs and stable caching.** Seal only the selected target's transitive inputs and toolchain. Key build units on relevant contents, and report which dependency or generated edge caused a cache miss. The last result recorded 135 changed live files during its run and no fleet hits.
3. **Explicit fleet health and native fallback.** Use a short queue deadline, publish executor and cache health, and fall back automatically to native execution on the same seal. Report queue, seal, compile, and test time separately so a slow run has an obvious cause.
4. **Generated validation for ownership and package graphs.** Make independent ownership boundaries and their declared dependency edges locally verifiable. Detect source limits, lock divergence, and path-length issues before the native build. Preserve one checked source of truth for shared package declarations.
5. **Driver-level contracts for retained control.** Teach the Store scheduler to distinguish paid local effects from original native-control turns. Test that a child enters only after the parent action has settled, that each receipt is charged once, and that recovery advances the same pending frame. Keep the fixture on the same entry point as production.
6. **Lane metrics and changed-target scheduling.** Use measured memory and CPU per build lane to schedule independent targets. Track first-result time, rebuild p50/p95, cache hit rates, and peak memory. On a shared worktree, label stale results by seal and queue the smallest targeted rerun.
